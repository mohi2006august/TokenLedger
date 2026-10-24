import { recordUsage } from "../client";

/**
 * Wraps an OpenAI client instance to automatically record usage events to TokenLedger.
 */
export function wrapOpenAI<T extends { chat?: { completions?: { create?: Function } } }>(openaiClient: T): T {
  if (!openaiClient?.chat?.completions?.create) {
    return openaiClient;
  }

  const originalCreate = openaiClient.chat.completions.create.bind(openaiClient.chat.completions);

  openaiClient.chat.completions.create = async function (params: any, options?: any) {
    const start = Date.now();
    const result = await originalCreate(params, options);
    const latency = Date.now() - start;

    try {
      if (result?.usage) {
        recordUsage({
          provider: "openai",
          model: params.model || result.model || "unknown",
          inputTokens: result.usage.prompt_tokens || 0,
          outputTokens: result.usage.completion_tokens || 0,
          cacheReadTokens: result.usage.prompt_tokens_details?.cached_tokens || 0,
          latencyMs: latency,
        });
      }
    } catch {
      // Never throw from FinOps interceptor
    }

    return result;
  };

  return openaiClient;
}
