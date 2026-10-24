import os
from pathlib import Path
import docx
from docx.shared import Inches, Pt, RGBColor
from docx.enum.text import WD_ALIGN_PARAGRAPH

root = Path(__file__).resolve().parent.parent

# Files to include (all .md except README.md)
md_files = [
    "PRD.md",
    "SYSTEM_ARCHITECTURE.md",
    "TECHNICAL.md",
    "DESIGN.md",
    "BRAIN.md",
    "CLAUDE.md",
]

docs_dir = root / "docs"
docs_dir.mkdir(exist_ok=True)

# 1. Generate consolidated Markdown file
combined_md_content = """# TokenLedger: Consolidated Documentation

> This document unifies all system specifications, product requirements, technical designs, visual guidelines, and architectural blueprints for the TokenLedger platform.

## Table of Contents

- [1. Product Requirements Document (PRD.md)](#1-product-requirements-document)
- [2. System Architecture (SYSTEM_ARCHITECTURE.md)](#2-system-architecture)
- [3. Technical Specification (TECHNICAL.md)](#3-technical-specification)
- [4. Design Document (DESIGN.md)](#4-design-document)
- [5. Concept Primers & Brain (BRAIN.md)](#5-concept-primers--brain)
- [6. AI Assistant Instructions (CLAUDE.md)](#6-claude-and-ai-instructions)

---

"""

# 2. Setup Word Document (.docx)
doc = docx.Document()

# Set standard styles
title_p = doc.add_paragraph()
title_run = title_p.add_run("TokenLedger: Complete System Documentation")
title_run.font.size = Pt(24)
title_run.font.bold = True
title_run.font.color.rgb = RGBColor(217, 70, 239) # Fuchsia accent

sub_p = doc.add_paragraph()
sub_run = sub_p.add_run("FinOps for AI startups connecting LLM token spend to gross margins, burn rate, and CAC payback.")
sub_run.font.size = Pt(12)
sub_run.font.italic = True

doc.add_heading("Table of Contents", level=1)
for f_name in md_files:
    doc.add_paragraph(f"• {f_name}", style='List Bullet')

doc.add_page_break()

for f_name in md_files:
    file_path = root / f_name
    if not file_path.exists():
        continue
    
    with open(file_path, "r", encoding="utf-8") as f:
        content = f.read()
    
    # Also copy individual file to docs/
    with open(docs_dir / f_name, "w", encoding="utf-8") as f:
        f.write(content)
        
    combined_md_content += f"\n\n# Document: {f_name}\n\n"
    combined_md_content += content
    combined_md_content += "\n\n---\n"
    
    # Add to .docx
    doc.add_heading(f_name, level=1)
    for line in content.splitlines():
        line_stripped = line.strip()
        if line_stripped.startswith("# "):
            doc.add_heading(line_stripped[2:], level=2)
        elif line_stripped.startswith("## "):
            doc.add_heading(line_stripped[3:], level=3)
        elif line_stripped.startswith("### "):
            doc.add_heading(line_stripped[4:], level=4)
        elif line_stripped.startswith("- "):
            doc.add_paragraph(line_stripped[2:], style='List Bullet')
        elif line_stripped.startswith("> "):
            p = doc.add_paragraph()
            r = p.add_run(line_stripped[2:])
            r.font.italic = True
        elif line_stripped:
            doc.add_paragraph(line)

# Save combined Markdown files
with open(docs_dir / "DOCUMENTATION.md", "w", encoding="utf-8") as f:
    f.write(combined_md_content)

with open(root / "DOCS.md", "w", encoding="utf-8") as f:
    f.write(combined_md_content)

# Save Word Docx file
docx_path = docs_dir / "TokenLedger_Documentation.docx"
doc.save(str(docx_path))

docx_root_path = root / "TokenLedger_Documentation.docx"
doc.save(str(docx_root_path))

print(f"Generated docs successfully!")
print(f"Markdown: {docs_dir / 'DOCUMENTATION.md'}")
print(f"DOCS.md: {root / 'DOCS.md'}")
print(f"Word Docx: {docx_path}")

