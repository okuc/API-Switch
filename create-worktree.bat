@echo off
cd /d D:\mygit\API-Switch
git worktree add ..\API-Switch-worktree -b feat/secure-feature
git worktree list
pause