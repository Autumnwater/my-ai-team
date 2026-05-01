# CLAUDE.md

## 项目概述
AI 团队协作项目 - 管理 AI agents、skills、文章和模板资源

## 目录结构
- `agents/` - AI 代理配置
- `articles/` - 文章内容
- `context/` - 上下文资料
- `output/` - 输出结果
- `skills/` - 技能定义
- `templates/` - 模板文件

## MCP Policy
| Server | Status | Purpose |
|--------|--------|---------|
| context7 | ✅ Always | 技术文档查询 |

## 开发规范

### 原则
- 所有 Skills 和规则必须限定在项目范围内，不得安装到全局
- 使用 pnpm 作为包管理器，严禁使用 npm
- 优先使用中文进行文档和注释

### 文件管理
- 配置文件使用 JSON 格式
- 文档使用 Markdown 格式
- 保持目录结构清晰有序
