# CCUBar for Windows

macOS [CCUBar](https://github.com/peten486/CCUBar)의 Windows 포팅.  
시스템 트레이에 Claude.ai 5시간 세션 / 7일 주간 / 7일 Sonnet 쿼터를 표시합니다.

---

## 아키텍처

```
[Edge/Chrome 확장] ──NativeMessaging──▶ [ccubar_nmhost.exe]
                                                │
                                        POST /api/session_key
                                                │
                                        [Python Flask bridge]
                                                │
                                        GET claude.ai/api/usage
                                                │
                                    ◀── JSON ──[CCUBar.exe (Tauri)]
                                                │
                                        시스템 트레이 아이콘 + 팝오버
```

---

## 개발 환경 설정

### 필수 도구 설치

```powershell
# 1. Rust (MSVC 타겟)
winget install Rustlang.Rustup
rustup default stable
rustup target add x86_64-pc-windows-msvc

# 2. Visual Studio 2022 Build Tools (C++ 워크로드)
winget install Microsoft.VisualStudio.2022.BuildTools

# 3. Node.js (Tauri CLI용)
winget install OpenJS.NodeJS.LTS

# 4. Python 3.12
winget install Python.Python.3.12

# 5. Tauri CLI
npm install -g @tauri-apps/cli@^2.0
```

---

## v0.1 개발 순서

### Step 1 — NM Host 빌드

```powershell
cd nmhost
cargo build --release
# → target/release/ccubar_nmhost.exe
```

### Step 2 — Bridge 의존성 설치

```powershell
cd bridge
pip install -r requirements.txt
```

### Step 3 — 확장 로드 + 등록

1. Chrome: `chrome://extensions` → 개발자 모드 → "압축 해제된 확장 프로그램 로드" → `extension/` 폴더 선택
2. Edge: `edge://extensions` → 동일하게 진행
3. 각 브라우저에서 확장 ID 복사 후:

```powershell
.\scripts\register.ps1 `
  -ChromeExtId "YOUR_CHROME_EXT_ID" `
  -EdgeExtId   "YOUR_EDGE_EXT_ID" `
  -HostExePath "$PWD\nmhost\target\release\ccubar_nmhost.exe"
```

4. 브라우저 완전 종료 후 재시작

### Step 4 — 개발 모드 실행

```powershell
# 터미널 1: Bridge 수동 시작
cd bridge
python claude_usage_bridge.py --port 7823 --verbose

# 터미널 2: Tauri 앱
cd src-tauri
cargo tauri dev
```

### Step 5 — 동작 확인

1. claude.ai에 로그인 → 확장 popup에서 "연결됨 (키 있음)" 확인
2. 트레이 아이콘이 녹색 진행바로 변경 확인
3. 트레이 좌클릭 → 팝오버에서 3개 쿼터 + 카운트다운 확인

---

## 릴리스 빌드

```powershell
# NM host → Tauri binaries 복사
cd nmhost
cargo build --release
copy target\release\ccubar_nmhost.exe `
  ..\src-tauri\binaries\ccubar_nmhost-x86_64-pc-windows-msvc.exe

# Tauri NSIS 인스톨러 빌드
cd ..\src-tauri
cargo tauri build
# 산출물: src-tauri/target/release/bundle/nsis/CCUBar_0.1.0_x64-setup.exe
```

---

## 검증 (curl)

```powershell
curl http://127.0.0.1:7823/api/health

curl -X POST http://127.0.0.1:7823/api/session_key `
  -H "Content-Type: application/json" `
  -d '{"session_key":"sk-ant-sid01-YOUR-KEY"}'

curl http://127.0.0.1:7823/api/usage
```

---

## 보안

- sessionKey는 **메모리에만** 보관, 디스크 저장 없음
- bridge는 **127.0.0.1**에만 바인딩
- NM host `allowed_origins`는 등록된 확장 ID만 허용
- claude.ai 이외 외부 네트워크 통신 없음

---

## 라이선스

MIT
