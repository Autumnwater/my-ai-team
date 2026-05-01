---
name: project-scope-rule
description: 项目级技能和规则配置原则
type: feedback
---

# 项目范围规则

## 规则内容
**所有在当前项目中创建的 Skills 和 Claude 规则，必须限定在项目范围内，不得安装到全局。**

## Why: 项目隔离与团队协作

### 避免的问题
- **全局污染** - 不同项目的规范冲突
- **Token 浪费** - 无关项目加载不必要的技能
- **协作混乱** - 团队成员被强制使用不适合的规则

### 带来的优势
- **清晰边界** - 每个项目有独立的规范
- **按需加载** - 只加载当前项目需要的技能
- **团队共享** - 通过 Git 共享项目级配置

## How to apply: 实施指南

### Skills 安装

**❌ 错误：全局安装**
```bash
npx skills add some-skill -g
```

**✅ 正确：项目级安装**
```bash
npx skills add some-skill
# 或者手动创建到 .claude/skills/
```

### 配置文件位置

| 配置类型 | 全局位置 | 项目位置（推荐） |
|----------|----------|------------------|
| Skills | `~/.agents/skills/` | `.claude/skills/` |
| Settings | `~/.claude/settings.json` | `.claude/settings.json` |
| Memory | `~/.claude/memory/` | `.claude/memory/` |
| CLAUDE.md | `~/CLAUDE.md` | `./CLAUDE.md` |
