import { getCurrentTags } from "./context";

export interface UsageEventInput {
  provider: string;
  model: string;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens?: number;
  cacheWriteTokens?: number;
  latencyMs?: number;
  customerId?: string;
  feature?: string;
  plan?: string;
  metadata?: Record<string, unknown>;
  ts?: string;
}

export interface ClientConfig {
  apiUrl?: string;
  apiKey?: string;
  batchSize?: number;
  flushIntervalMs?: number;
  maxBufferSize?: number;
}

export class TokenLedgerClient {
  private apiUrl: string;
  private apiKey: string;
  private batchSize: number;
  private flushIntervalMs: number;
  private maxBufferSize: number;
  private buffer: Array<Record<string, unknown>> = [];
  private timer: NodeJS.Timeout | null = null;
  private droppedCount: number = 0;

  constructor(config: ClientConfig = {}) {
    this.apiUrl = (config.apiUrl || process.env.TOKENLEDGER_API_URL || "http://localhost:8000").replace(/\/$/, "");
    this.apiKey = config.apiKey || process.env.TOKENLEDGER_API_KEY || "";
    this.batchSize = config.batchSize || 50;
    this.flushIntervalMs = config.flushIntervalMs || 2000;
    this.maxBufferSize = config.maxBufferSize || 10000;

    this.startFlushTimer();
  }

  public recordUsage(input: UsageEventInput): void {
    try {
      const activeTags = getCurrentTags();
      const customerId = input.customerId || activeTags.customerId || "untagged";
      const feature = input.feature || activeTags.feature || "untagged";
      const plan = input.plan || activeTags.plan || "untracked";

      if (this.buffer.length >= this.maxBufferSize) {
        this.droppedCount++;
        if (this.droppedCount % 100 === 1) {
          console.warn(`[TokenLedger] Buffer full, dropped ${this.droppedCount} events.`);
        }
        return;
      }

      const eventPayload = {
        ts: input.ts || new Date().toISOString(),
        provider: input.provider,
        model: input.model,
        customer_id: customerId,
        feature: feature,
        plan: plan,
        input_tokens: Math.max(0, input.inputTokens),
        output_tokens: Math.max(0, input.outputTokens),
        cache_read_tokens: Math.max(0, input.cacheReadTokens || 0),
        cache_write_tokens: Math.max(0, input.cacheWriteTokens || 0),
        latency_ms: Math.max(0, input.latencyMs || 0),
        metadata: input.metadata,
      };

      this.buffer.push(eventPayload);

      if (this.buffer.length >= this.batchSize) {
        this.flush();
      }
    } catch {
      // Never throw into user application code
    }
  }

  public async flush(): Promise<void> {
    if (this.buffer.length === 0) return;

    const eventsToFlush = [...this.buffer];
    this.buffer = [];

    const url = `${this.apiUrl}/v1/events`;
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      "User-Agent": "TokenLedger-TS-SDK/0.1.0",
    };
    if (this.apiKey) {
      headers["Authorization"] = `Bearer ${this.apiKey}`;
    }

    try {
      await fetch(url, {
        method: "POST",
        headers,
        body: JSON.stringify({ events: eventsToFlush }),
      });
    } catch {
      // Graceful network drop
    }
  }

  private startFlushTimer(): void {
    if (typeof setInterval !== "undefined") {
      this.timer = setInterval(() => {
        if (this.buffer.length > 0) {
          this.flush();
        }
      }, this.flushIntervalMs);
      if (this.timer.unref) {
        this.timer.unref();
      }
    }
  }

  public shutdown(): void {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }
    this.flush();
  }
}

let defaultClient: TokenLedgerClient | null = null;

export function getDefaultClient(): TokenLedgerClient {
  if (!defaultClient) {
    defaultClient = new TokenLedgerClient();
  }
  return defaultClient;
}

export function recordUsage(input: UsageEventInput): void {
  getDefaultClient().recordUsage(input);
}

export function flush(): Promise<void> {
  return getDefaultClient().flush();
}
