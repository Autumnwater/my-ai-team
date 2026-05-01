# 包管理器规范

## 规则内容
**严禁使用 npm 安装组件包，必须使用 pnpm。**

## Why: 统一包管理工具

### 避免的问题
- **锁文件冲突** - npm 和 pnpm 生成的锁文件不兼容
- **依赖不一致** - 不同包管理器解析依赖策略不同
- **磁盘浪费** - npm 无全局缓存机制

### pnpm 的优势
- **节省磁盘空间** - 全局内容寻址存储
- **安装速度快** - 高效的并行下载和硬链接机制
- **严格的依赖树** - 防止幽灵依赖

## How to apply: 实施指南

### 安装依赖

**❌ 严禁**
```bash
npm install
npm i
npm add <package>
```

**✅ 正确用法**
```bash
pnpm install
pnpm add <package>
pnpm add -D <package>          # 开发依赖
```

### 运行脚本

**❌ 严禁**
```bash
npm run dev
npm run build
```

**✅ 正确用法**
```bash
pnpm dev
pnpm build
```

### 命令对照

| npm 命令 | pnpm 等价命令 |
|----------|---------------|
| `npm ci` | `pnpm install --frozen-lockfile` |
| `npm update` | `pnpm update` |
| `npm uninstall <pkg>` | `pnpm remove <pkg>` |
| `npm list` | `pnpm list` |
| `npx <pkg>` | `pnpm dlx <pkg>` |
