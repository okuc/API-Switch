# MY API Switch — Fork 开发工作流规范

> **本文件是 fork 开发的唯一操作标准。所有自定义功能的开发、上游同步、分支合并必须严格按照本文档的步骤执行。**

---

## 0. 核心原则

| # | 原则 | 说明 |
|---|------|------|
| 1 | **`main` 是只读上游镜像** | 永远不直接向 `main` 提交任何代码 |
| 2 | **新功能 = 新文件** | 尽量不修改上游文件。必须改时用 `[CUSTOM]` 标记 |
| 3 | **冲突只在 `custom-base` 解决** | 所有功能分支通过 rebase 继承 |
| 4 | **每次操作输出完整命令** | 每次合并/同步/更新，必须列出每一步执行的 exact 命令 |
| 5 | **rerere 始终启用** | 自动记忆冲突解决方案，避免重复解决 |

---

## 1. 一次性初始化设置

> 以下命令**只在首次配置仓库时执行一次**。

### 1.1 添加上游仓库（upstream）

```powershell
# 添加原始仓库为 upstream 远程
git remote add upstream https://github.com/wang1970/API-Switch

# 验证 remote 配置
git remote -v
# 预期输出：
# origin    https://github.com/<你的账号>/API-Switch (fetch)
# origin    https://github.com/<你的账号>/API-Switch (push)
# upstream  https://github.com/wang1970/API-Switch (fetch)
# upstream  https://github.com/wang1970/API-Switch (push)
```

### 1.2 创建 custom-base 分支

```powershell
# 确保当前在 main 分支，且与上游最新代码一致
git checkout main
git pull upstream main --ff-only
git push origin main

# 从 main 创建 custom-base 分支
git checkout -b custom-base
git push origin custom-base

# 设置 custom-base 跟踪 origin
git branch --set-upstream-to=origin/custom-base custom-base
```

### 1.3 启用 rerere（记住冲突解决方案）

```powershell
# 全局启用（推荐，所有仓库都受益）
git config --global rerere.enabled true

# 验证是否生效
git config --global rerere.enabled
# 预期输出：true
```

### 1.4 设置开发规范（可选但推荐）

```powershell
# 设置 pull 为 rebase 模式（避免意外产生 merge commit）
git config --global pull.rebase true
```

### ✅ 初始化完成检查清单

- [ ] `git remote -v` → 看到 `origin` 和 `upstream`
- [ ] `git branch -a` → 看到 `main` 和 `custom-base`
- [ ] `git config --global rerere.enabled` → 输出 `true`
- [ ] 当前分支在 `custom-base`

---

## 2. 日常同步上游工作流

> 执行频率：**每周至少一次**，或在每次开始新功能开发之前。
>
> ⚠️ **执行此流程时，每一步都要输出执行的完整命令及其输出。**

### 步骤 2.1：暂存当前工作

```powershell
# 如果当前有未提交的修改，先 stash
git status

# 如果有未提交修改：
git stash push -m "temp: 暂存 $(date)"

# 记录：当前 stash 列表
git stash list
```

### 步骤 2.2：更新 main（上游镜像）

```powershell
# 切换到 main 分支
git checkout main

# 拉取上游最新代码（必须使用 --ff-only，确保线性历史）
git pull upstream main --ff-only

# 推送到你的 origin（保持 GitHub 上的 main 与上游一致）
git push origin main

# 记录操作结果：
# - git log --oneline -3 查看最新的 3 个提交
# - 记录新拉取到的提交 SHA 和提交信息
```

### 步骤 2.3：rebase custom-base

```powershell
# 切换到 custom-base
git checkout custom-base

# 将 custom-base rebase 到最新的 main 上
git rebase main
```

**在此步骤中，可能出现以下情况：**

#### 情况 A：rebase 成功（无冲突）

```
Successfully rebased and updated refs/heads/custom-base.
```

继续执行：
```powershell
git push origin custom-base --force-with-lease
```

#### 情况 B：rebase 冲突（CONFLICT）

```
CONFLICT (content): Merge conflict in <文件名>
...
Resolve all conflicts manually, mark them as resolved with
"git add/rm <conflicted files>", then run "git rebase --continue".
```

**冲突解决步骤：**

```powershell
# 1. 查看冲突文件列表
git status

# 2. 逐个文件解决冲突
#    打开冲突文件，搜索 <<<<<<< HEAD / ======= / >>>>>>>
#    判断保留上游代码、自定义代码，或两者合并

# 3. 标记已解决
git add <已解决的文件>

# 4. 继续 rebase
git rebase --continue

# 5. 系统会打开编辑器编辑提交信息
#    默认信息格式：<上游 commit 信息>
#    在提交信息末尾添加一行注释：rebase: resolved conflicts with upstream
#    保存退出

# 6. 如果还有更多冲突，重复步骤 2-5

# 7. 全部解决后，强制推送
git push origin custom-base --force-with-lease
```

**冲突解决记录要求：**
在解决完冲突后，输出以下信息：
```
[CONFLICT RESOLVED]
文件: <路径>
冲突内容: <简要描述冲突原因>
解决方案: <选择了上游/保留了自定义/手动合并>
```

### 步骤 2.4：更新各功能分支

对于每个存在的 `feat/xxx` 分支，执行：

```powershell
# 切换到功能分支
git checkout feat/xxx

# rebase 到最新的 custom-base
git rebase custom-base

# 如果无冲突，强制推送
git push origin feat/xxx --force-with-lease

# 如果有冲突，同 2.3 情况 B 的处理方式
```

### 步骤 2.5：恢复工作现场

```powershell
# 回到 custom-base
git checkout custom-base

# 如果步骤 2.1 有 stash
git stash pop
```

### ✅ 同步完成检查清单

- [ ] `git log --oneline main..custom-base` → 看到你的自定义提交（确认自定义代码还在）
- [ ] `cargo test` → 全部通过
- [ ] `pnpm typecheck` → 无类型错误
- [ ] `pnpm build:renderer`（至少前端能编译）

---

## 3. 新增功能开发流程

### 3.1 创建功能分支

```powershell
# 确保基于最新的 custom-base
git checkout custom-base

# 拉取最新代码（已包含上游更新）
git pull origin custom-base

# 创建功能分支
git checkout -b feat/<功能名称>

# 推送到远程（让 GitHub 也有记录）
git push origin feat/<功能名称>

# 记录：
git log --oneline -3
# 确认当前分支在正确的起点上
```

**分支命名规范：**

| 类型 | 格式 | 示例 |
|------|------|------|
| 新功能 | `feat/<英文简述>` | `feat/custom-model-tag` |
| 修复 | `fix/<英文简述>` | `fix/proxy-timeout` |
| 重构 | `refactor/<英文简述>` | `refactor/config-reader` |
| 实验性 | `exp/<英文简述>` | `exp/web-search-tool` |

### 3.2 开发与提交

```powershell
# 开发过程中的常规操作
git add <文件>
git commit -m "feat(custom): 做了什么改动"

# 提交信息规范：
# feat(custom): 新功能
# fix(custom): 修复 bug
# chore(custom): 杂项（配置、工具等）
```

**代码隔离规范（重要）：**

```
✅ 允许：
  - src-tauri/src/custom/          下创建新模块
  - src/custom/                     下创建新组件
  - src-tauri/src/commands/custom_*.rs  新命令文件
  - src-tauri/src/proxy/custom/    下创建新路由/处理器

❌ 避免：
  - 修改 upstream 已有文件（除非绝对必要）
  
🔶 必须修改 upstream 文件时：
  1. 在改动处添加注释标记：
     // [CUSTOM] <原因> - <日期>
  2. 在提交信息中说明修改了哪些上游文件
```

### 3.3 功能完成 → 合并回 custom-base

```powershell
# 1. 先做一次同步，确保在最新代码上
git checkout main
git pull upstream main --ff-only
git push origin main

git checkout custom-base
git rebase main
git push origin custom-base --force-with-lease

# 2. 回到功能分支，rebase 到最新 custom-base
git checkout feat/<功能名称>
git rebase custom-base

# 3. 合并到 custom-base
git checkout custom-base
git merge feat/<功能名称> --no-ff

# 4. 推送 custom-base
git push origin custom-base

# 5. 删除功能分支（本地 + 远程）
git branch -d feat/<功能名称>
git push origin --delete feat/<功能名称>
```

### ✅ 功能开发完成检查清单

- [ ] `cargo test` → 全部通过
- [ ] `pnpm typecheck` → 无类型错误
- [ ] 自定义代码位置符合隔离规范
- [ ] 所有修改上游文件的地方都有 `[CUSTOM]` 标记
- [ ] 功能分支已合并到 `custom-base` 并删除
- [ ] `custom-base` 已推送到 `origin`

---

## 4. 查看自定义改动（审计用）

任何时候想快速查看 fork 相对于上游有哪些自定义修改：

```powershell
# 查看所有被修改的文件列表（不含新增文件）
git diff upstream/main --name-only

# 查看所有新增的自定义文件
git diff upstream/main --diff-filter=A --name-only

# 查看所有自定义提交历史
git log main..custom-base --oneline

# 查看某个文件的详细自定义改动
git diff upstream/main -- <文件路径>
```

---

## 5. 命令执行透明化原则

> **这是对本工作流的所有操作者的硬性要求。**

### 5.1 每次执行同步/合并/更新操作时，必须明确输出：

```
═══════════════════════════════════════
[工作流] 正在执行：<操作名称>
═══════════════════════════════════════

[步骤 1] <命令>
[输出] <命令的实际执行输出>

[步骤 2] <命令>
[输出] <命令的实际执行输出>

...

[结果] <成功/失败>
═══════════════════════════════════════
```

### 5.2 操作前必须声明的信息

在任何涉及分支变更的操作之前，必须明确告知：

1. **当前分支**: `当前在 <分支名>`
2. **将要执行的命令**: `即将执行：<逐条列出命令>`
3. **预期结果**: `预期：<描述操作完成后应该看到的状态>`
4. **风险说明**: `风险：<如果有冲突可能，哪些文件可能冲突>`

### 5.3 示例

```
═══════════════════════════════════════
[工作流] 正在执行：同步上游代码到 custom-base
═══════════════════════════════════════

⚠️ 当前状态：
  - 当前分支：custom-base
  - 当前有 2 个未提交的修改（已 stash）
  - upstream/main 有 5 个新提交

[步骤 1] git checkout main
[输出] Switched to branch 'main'

[步骤 2] git pull upstream main --ff-only
[输出] Updating abc123..def456
[输出] Fast-forward
[输出]  src/proxy/router.rs | 10 ++++++++--
[输出]  1 file changed, 8 insertions(+), 2 deletions(-)

[步骤 3] git push origin main
[输出] Everything up-to-date

[步骤 4] git checkout custom-base
[输出] Switched to branch 'custom-base'

[步骤 5] git rebase main
[输出] Successfully rebased and updated refs/heads/custom-base.
[输出] ✅ 无冲突

[步骤 6] git push origin custom-base --force-with-lease
[输出] Everything up-to-date

═══════════════════════════════════════
[结果] 同步成功 ✅
  - main 已更新到上游最新 (def456)
  - custom-base 已 rebase 完毕
  - 无冲突发生
═══════════════════════════════════════
```

---

## 6. 异常处理

### 6.1 rebase 冲突无法解决

如果某个冲突你无法判断如何处理：

```powershell
# 中止 rebase，回到之前的干净状态
git rebase --abort

# 恢复到之前的分支
git checkout custom-base
```

然后需要人工审查冲突内容后再重新尝试。

### 6.2 误操作恢复

```powershell
# 如果不小心在 main 上提交了
git reset --hard upstream/main

# 如果 --force-with-lease 失败（说明远程有其他人推送）
# 先 fetch，检查差异
git fetch origin
git log origin/custom-base..custom-base
# 确认无误后再强制推送
git push origin custom-base --force
```

### 6.3 同步后发现自定义功能被破坏

```powershell
# 查看 custom-base 的操作历史
git reflog

# 回到上一次成功的状态
git checkout -b recovery-branch custom-base@{1}

# 对比差异
git diff custom-base recovery-branch
```

---

## 附录：速查表

| 场景 | 命令 |
|------|------|
| 更新上游镜像 | `git checkout main && git pull upstream main --ff-only && git push origin main` |
| Rebase custom-base | `git checkout custom-base && git rebase main && git push origin custom-base --force-with-lease` |
| 新建功能分支 | `git checkout custom-base && git checkout -b feat/xxx && git push origin feat/xxx` |
| 合并功能分支 | `git checkout custom-base && git merge feat/xxx --no-ff && git push origin custom-base` |
| 删除功能分支 | `git branch -d feat/xxx && git push origin --delete feat/xxx` |
| 查看自定义代码 | `git diff upstream/main --name-only` |
| 查看自定义提交 | `git log main..custom-base --oneline` |
