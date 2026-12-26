# Git과 GitHub 명령어 가이드

이 프로젝트에서 사용하는 순서: **main 최신화 → 작업 브랜치 생성 → 수정 → 커밋 → 푸시 → main 병합**.
`git`은 코드 이력을 관리하고, `gh`는 GitHub 로그인과 PR을 관리하는 CLI입니다.
명령이 오류로 끝나면 다음 단계로 넘어가지 말고 오류부터 확인하세요.

## 1. 작업 폴더와 현재 상태

```bash
cd /Users/iseoin/rust-ai-system-lab
git status
git branch --show-current
git remote -v
```

- `status`: 수정된 파일과 커밋할 파일 확인.
- `branch --show-current`: 현재 작업 브랜치 확인.
- `remote -v`: GitHub 저장소 주소 확인. 여기서는 `soteria-SW-Engineer/GPU-Stress-Tester`.
- `origin`: 이 GitHub 원격 저장소에 붙인 이름.

2026-12-17 기준 버튼 작업 브랜치는 **`feat/add-buttons`**입니다. 이미 생성했으므로 지금 다시 만들 필요는 없습니다.

## 2. GitHub CLI 로그인과 계정 전환

로그인된 계정 확인:

```bash
gh auth status
gh api user --jq .login
```

저장된 회사 계정으로 전환:

```bash
gh auth switch --hostname github.com --user soteria-SW-Engineer
```

저장된 개인 계정으로 전환:

```bash
gh auth switch --hostname github.com --user leeseoin
```

`switch`는 이미 로그인해 둔 계정 사이에서 전환합니다. 계정이 목록에 없다면 브라우저로 로그인합니다.
브라우저에서도 원하는 GitHub 계정이 선택되어 있는지 확인하세요. [계정 전환 공식 문서](https://cli.github.com/manual/gh_auth_switch), [로그인 공식 문서](https://cli.github.com/manual/gh_auth_login).

```bash
gh auth login --hostname github.com --git-protocol https --web
```

저장소 접근 확인:

```bash
gh repo view soteria-SW-Engineer/GPU-Stress-Tester --json nameWithOwner,viewerPermission
```

`Repository not found`는 주소 오류뿐 아니라 비공개 저장소에 접근할 수 없는 계정일 때도 발생할 수 있습니다.
이번에는 `leeseoin`에서 `soteria-SW-Engineer`로 바꾸어 해결했습니다.
Git만 다른 자격 증명을 계속 쓰는 경우 `gh auth setup-git --hostname github.com`으로 Git에 gh 인증을 연결할 수 있습니다.
이 명령은 Git 인증 도우미 설정을 변경하므로 현재 사용하는 인증 방식을 확인한 뒤 실행하세요.

커밋에 기록되는 작성자 이름과 이메일은 로그인 계정과 별도입니다. 다음 명령으로 확인할 수 있습니다.

```bash
git config user.name
git config user.email
```

## 3. 새 브랜치 만들기

다음 작업을 새로 시작할 때 사용합니다. 수정 중인 파일은 먼저 커밋하거나 별도로 보관하세요.
아래 `feat/next-feature`는 예시 이름이므로 실제 작업명으로 바꿉니다.

```bash
git switch main
git pull --ff-only origin main
git switch -c feat/next-feature
```

이미 있는 브랜치로 이동할 때는 `-c`를 빼면 됩니다.

```bash
git switch feat/add-buttons
```

| 작업 종류      | 브랜치 예시           |
| -------------- | --------------------- |
| 기능 추가      | `feat/add-buttons`    |
| 오류 수정      | `fix/metrics-display` |
| 문서 작성      | `docs/git-guide`      |
| 코드 구조 정리 | `refactor/run-report` |

## 4. 변경 확인하고 커밋하기

커밋은 **내 컴퓨터에 작업 이력을 저장**하는 것입니다. GitHub 업로드는 다음 단계인 push입니다.

```bash
git status --short
git diff
```

커밋할 파일을 선택합니다. 아래는 이번에 만든 문서 파일을 선택하는 실제 예시입니다.
버튼 코드도 커밋하려면 해당 파일 경로를 같은 방식으로 추가하세요.

```bash
git add docs/Git_GitHub_명령어_가이드.md
git diff --cached --stat
git diff --cached
```

선택한 파일이 문서뿐이라면:

```bash
git commit -m "docs: Git 및 GitHub 명령어 가이드 추가"
```

버튼 구현 파일을 선택했다면 커밋 메시지는 `feat: 테스트 실행 버튼 추가`처럼 실제 변경에 맞춥니다.
`git add .`는 현재 폴더 아래 새 파일과 변경을 함께 선택하므로, 백업 파일, 압축 파일, 실험 생성물이 섞이는지 먼저 확인하세요.
`.env`, API 키, 비밀번호가 든 파일은 포함하지 않습니다.

### 커밋 메시지 규칙

이 프로젝트에서 사용할 권장 형식은 **`종류: 무엇을 변경했는지`**입니다. Git의 강제 규칙은 아닙니다.

| 종류       | 용도                      | 예시                                |
| ---------- | ------------------------- | ----------------------------------- |
| `feat`     | 새 기능                   | `feat: 테스트 중지 버튼 추가`       |
| `fix`      | 버그 수정                 | `fix: 요청 수 입력의 앞자리 0 제거` |
| `refactor` | 동작을 유지하며 구조 개선 | `refactor: 지표 계산 로직 분리`     |
| `style`    | 코드 공백과 포맷 정리     | `style: 코드 포맷 정리`             |
| `docs`     | 문서 변경                 | `docs: 온프레미스 실행 안내 수정`   |
| `test`     | 테스트 변경               | `test: worker 종료 동작 검증 추가`  |
| `chore`    | 빌드, 설정, 관리 작업     | `chore: Docker 빌드 설정 정리`      |

한 커밋에는 관련된 작업을 묶고, `수정`, `작업 완료`처럼 내용이 드러나지 않는 메시지는 피합니다.
화면 배치나 색상처럼 사용자에게 보이는 동작이나 디자인 변경은 여기서 말하는 코드 포맷용 `style`과 구분합니다.

## 5. 작업 브랜치 푸시하기

현재 브랜치가 `feat/add-buttons`인지 먼저 확인하고, 최초 푸시 때 원격 연결을 설정합니다.

```bash
git branch --show-current
git push -u origin feat/add-buttons
```

이후 같은 브랜치에서는:

```bash
git push
```

Git push는 코드 업로드입니다. 이미지 빌드, Docker Hub 업로드, 서버 재배포는 별도 작업입니다.

## 6. main에 병합하기

아래 A와 B는 대안입니다. **한 가지 방법을 선택**합니다. 작업을 커밋하고 필요한 테스트를 통과한 뒤 진행하세요.

### A. 로컬에서 병합하고 main 푸시

이번에 사용한 방식입니다. main에 직접 push할 권한이 있어야 합니다.

```bash
git switch main
git pull --ff-only origin main
git merge --ff-only feat/add-buttons
git push origin main
```

`--ff-only`는 main에서 작업 브랜치까지 이력이 이어질 때만 병합합니다.
main에도 별도 커밋이 생겨 갈라졌다면 실패하며 이력을 강제로 덮어쓰지 않습니다.
그때는 양쪽 변경을 확인한 뒤 일반 merge를 사용하거나 아래 PR 방식으로 진행합니다. [Git merge 공식 문서](https://git-scm.com/docs/git-merge).

일반 merge가 필요한 경우, main에서 실행합니다.

```bash
git merge feat/add-buttons
```

충돌이 나면 `git status`에 나온 파일의 충돌 표시를 정리하고, 해결한 파일을 `git add`한 뒤 `git commit`합니다.
해결 결과를 테스트한 다음 `git push origin main`을 실행합니다.
진행 중인 병합을 취소하려면 `git merge --abort`를 사용합니다.

### B. GitHub PR로 검토 후 병합

작업 브랜치에서 실행합니다. PR은 작업 브랜치의 변경을 main에 합치기 위한 검토 요청입니다.

```bash
git switch feat/add-buttons
git push -u origin feat/add-buttons
gh pr create --base main --head feat/add-buttons --title "feat: 버튼 추가" --body "변경한 버튼 동작과 테스트 결과를 실제 내용에 맞게 작성하세요."
gh pr view --web
gh pr checks
```

변경 내용을 확인하고 설정된 CI 검사가 통과했을 때 병합합니다.
검사가 없는 저장소라면 `checks`가 없다고 나올 수 있으며, 테스트 통과를 뜻하지는 않습니다.

```bash
gh pr merge --merge
git switch main
git pull --ff-only origin main
```

`gh pr merge --merge`는 실제 GitHub PR을 병합합니다. 저장소 정책에서 요구하는 검토와 검사를 통과해야 합니다. [PR 병합 공식 문서](https://cli.github.com/manual/gh_pr_merge).

## 7. 자주 쓰는 확인 및 취소 명령

| 목적                          | 명령                                 |
| ----------------------------- | ------------------------------------ |
| 최근 커밋 확인                | `git log --oneline -5`               |
| 브랜치와 원격 연결 확인       | `git branch -vv`                     |
| 원격 정보만 갱신              | `git fetch origin`                   |
| 현재 브랜치 변경 파일 비교    | `git diff --stat origin/main...HEAD` |
| 선택한 파일의 스테이징만 취소 | `git restore --staged "파일경로"`    |
| 진행 중인 merge 취소          | `git merge --abort`                  |

`git restore --staged`는 커밋 대상으로 선택한 것만 해제하며 파일 수정 내용은 남깁니다.
`git fetch`는 원격 정보를 받고, `git pull`은 받은 변경을 현재 브랜치에 반영하는 단계까지 수행합니다.
`push --force`, `reset --hard`, `clean -fd`는 이 일상 작업 흐름에 필요하지 않습니다.
