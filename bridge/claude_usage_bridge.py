#!/usr/bin/env python3
"""
CCUBar Windows — Claude.ai 사용량 브리지

Native Messaging Host(ccubar_nmhost.exe)로부터 sessionKey를 주입받아
claude.ai 내부 API를 호출하고 결과를 JSON으로 반환하는 Flask 서버.

원본 peten486/CCUBar bridge/claude_usage_scraper.py에서 포팅:
- 브라우저 쿠키 추출 코드 제거 (Windows App-Bound Encryption 우회 불가)
- sessionKey는 POST /api/session_key 로만 주입
- 나머지 API 호출 로직은 원본과 동일하게 유지

보안:
- sessionKey는 메모리에만 보관, 디스크 저장 금지
- 127.0.0.1에만 바인딩
- 외부 호스트에서의 POST /api/session_key 거부
"""

import argparse
import configparser
import json
import logging
import os
import sys
import threading
import time
from datetime import datetime, timezone, timedelta
from logging.handlers import RotatingFileHandler

from flask import Flask, jsonify, request

try:
    from curl_cffi import requests as cffi_requests
    _HTTP_BACKEND = "curl_cffi"
except ImportError:
    import requests as cffi_requests  # type: ignore[no-reattr]
    _HTTP_BACKEND = "requests"

# ============================================================
# 경로 설정
# ============================================================

_DATA_DIR = os.path.join(os.environ.get("APPDATA", os.path.expanduser("~")), "CCUBar")
os.makedirs(_DATA_DIR, exist_ok=True)

_TOKEN_FILE = os.path.join(_DATA_DIR, "token.ini")
_LOG_FILE   = os.path.join(os.environ.get("LOCALAPPDATA", _DATA_DIR), "CCUBar", "bridge.log")
os.makedirs(os.path.dirname(_LOG_FILE), exist_ok=True)

# ============================================================
# 로깅
# ============================================================

def _setup_logger(verbose: bool) -> logging.Logger:
    logger = logging.getLogger("ccubar_bridge")
    logger.setLevel(logging.DEBUG)
    if logger.handlers:
        return logger

    fmt = logging.Formatter("[%(asctime)s] [%(levelname)s] %(message)s", datefmt="%H:%M:%S")

    fh = RotatingFileHandler(_LOG_FILE, maxBytes=500_000, backupCount=2, encoding="utf-8")
    fh.setLevel(logging.DEBUG)
    fh.setFormatter(fmt)
    logger.addHandler(fh)

    ch = logging.StreamHandler(sys.stderr)
    ch.setLevel(logging.DEBUG if verbose else logging.INFO)
    ch.setFormatter(fmt)
    logger.addHandler(ch)

    return logger


logger = logging.getLogger("ccubar_bridge")

# ============================================================
# 상태 (메모리 전용)
# ============================================================

_KEY_STORE: dict = {"session_key": None}
_ORG_ID:    dict = {"value": None}

_CACHE_LOCK = threading.Lock()
_USAGE_CACHE: dict = {"data": None, "fetched_at": 0.0}
CACHE_TTL_SECONDS = 25  # 폴링 주기(30s)보다 약간 짧게

# ============================================================
# org_id 퍼시스턴스 (token.ini — 키는 절대 저장 안 함)
# ============================================================

def _load_org_id() -> str | None:
    if not os.path.exists(_TOKEN_FILE):
        return None
    try:
        cfg = configparser.ConfigParser()
        cfg.read(_TOKEN_FILE, encoding="utf-8")
        return cfg.get("claude", "org_id").strip() or None
    except Exception:
        return None


def _save_org_id(org_id: str) -> None:
    try:
        cfg = configparser.ConfigParser()
        if os.path.exists(_TOKEN_FILE):
            cfg.read(_TOKEN_FILE, encoding="utf-8")
        if "claude" not in cfg:
            cfg["claude"] = {}
        cfg["claude"]["org_id"] = org_id
        with open(_TOKEN_FILE, "w", encoding="utf-8") as f:
            cfg.write(f)
        logger.info(f"org_id 저장 완료: {org_id[:8]}...")
    except Exception as e:
        logger.warning(f"org_id 저장 실패: {e}")

# ============================================================
# HTTP 헬퍼
# ============================================================

def _make_session(session_key: str):
    """curl_cffi Session (Chrome TLS 핑거프린트) 또는 requests Session."""
    if _HTTP_BACKEND == "curl_cffi":
        s = cffi_requests.Session(impersonate="chrome124")
    else:
        s = cffi_requests.Session()
    s.cookies.set("sessionKey", session_key, domain=".claude.ai")
    return s


def _discover_org_id(session_key: str) -> str | None:
    """GET /api/organizations → 첫 번째 UUID 반환."""
    try:
        s = _make_session(session_key)
        r = s.get("https://claude.ai/api/organizations", timeout=10)
        if r.status_code != 200:
            logger.warning(f"organizations 조회 실패: HTTP {r.status_code}")
            return None
        data = r.json()
        if isinstance(data, list) and data and isinstance(data[0], dict):
            uid = data[0].get("uuid") or data[0].get("id")
            if uid:
                logger.info(f"org_id 자동 탐지 성공: {uid[:8]}...")
                return uid
        logger.warning("organizations 응답에 UUID 없음")
    except Exception as e:
        logger.error(f"org_id 탐지 예외: {e}")
    return None


def _fetch_usage_from_api(session_key: str, org_id: str) -> tuple[dict | None, int]:
    """
    claude.ai usage API 호출.
    반환: (data_dict, status_code)  data_dict=None이면 오류.
    """
    url = f"https://claude.ai/api/organizations/{org_id}/usage"
    try:
        s = _make_session(session_key)
        r = s.get(url, timeout=10)
    except Exception as e:
        logger.error(f"HTTP 요청 실패: {e}")
        return None, 500

    if r.status_code in (401, 403):
        logger.warning(f"인증 실패 (HTTP {r.status_code}) — 세션 키 폐기")
        _KEY_STORE["session_key"] = None
        return None, r.status_code

    if r.status_code != 200:
        logger.error(f"usage API 실패: HTTP {r.status_code}")
        return None, r.status_code

    raw = r.json()
    result = {}

    for key in ("five_hour", "seven_day", "seven_day_sonnet"):
        period = raw.get(key, {}) if isinstance(raw.get(key), dict) else {}
        utilization = float(period.get("utilization", 0.0))
        resets_at   = period.get("resets_at")

        remaining_minutes: int = 0
        if resets_at:
            try:
                from dateutil import parser as dp
                ts = dp.isoparse(resets_at)
                now = datetime.now(timezone.utc)
                remaining_minutes = max(0, int((ts - now).total_seconds() / 60))
            except Exception:
                pass

        result[key] = {
            "utilization":       utilization,
            "remaining_minutes": remaining_minutes,
            "resets_at":         resets_at,
        }

    logger.info(
        f"사용량 조회 성공 — 5h:{result['five_hour']['utilization']:.0%} "
        f"7d:{result['seven_day']['utilization']:.0%}"
    )
    return result, 200

# ============================================================
# Flask 앱
# ============================================================

app = Flask(__name__)


@app.before_request
def _loopback_only():
    """POST /api/session_key는 127.0.0.1에서만 허용."""
    if request.path == "/api/session_key" and request.method == "POST":
        if request.remote_addr not in ("127.0.0.1", "::1"):
            return jsonify({"error": "forbidden"}), 403


@app.post("/api/session_key")
def api_set_session_key():
    data = request.get_json(silent=True) or {}
    key = (data.get("session_key") or "").strip()
    if not key:
        return jsonify({"error": "session_key required"}), 400

    _KEY_STORE["session_key"] = key
    _ORG_ID["value"] = None  # org_id 캐시 초기화 (키가 바뀌었으므로)

    with _CACHE_LOCK:
        _USAGE_CACHE["data"] = None
        _USAGE_CACHE["fetched_at"] = 0.0

    logger.info(f"sessionKey 수신: {key[:16]}...")
    return jsonify({"ok": True}), 200


@app.get("/api/health")
def api_health():
    return jsonify({"ok": True, "has_key": bool(_KEY_STORE["session_key"])}), 200


@app.get("/api/usage")
def api_usage():
    session_key = _KEY_STORE["session_key"]
    if not session_key:
        return jsonify({"error": "no_key", "hint": "Waiting for sessionKey from browser extension"}), 401

    # 캐시 확인
    with _CACHE_LOCK:
        age = time.monotonic() - _USAGE_CACHE["fetched_at"]
        if _USAGE_CACHE["data"] is not None and age < CACHE_TTL_SECONDS:
            logger.debug(f"캐시 적중 (age={age:.1f}s)")
            return jsonify(_USAGE_CACHE["data"]), 200

    # org_id 확보
    org_id = _ORG_ID["value"] or _load_org_id()
    if not org_id:
        org_id = _discover_org_id(session_key)
        if not org_id:
            return jsonify({"error": "org_id_discovery_failed"}), 503
        _save_org_id(org_id)
    _ORG_ID["value"] = org_id

    # API 호출
    data, status = _fetch_usage_from_api(session_key, org_id)
    if data is None:
        if status in (401, 403):
            return jsonify({"error": "auth_failed", "hint": "sessionKey expired — extension will re-push"}), 401
        return jsonify({"error": "api_failed", "status": status}), 503

    with _CACHE_LOCK:
        _USAGE_CACHE["data"] = data
        _USAGE_CACHE["fetched_at"] = time.monotonic()

    return jsonify(data), 200

# ============================================================
# 엔트리포인트
# ============================================================

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="CCUBar Windows Bridge")
    parser.add_argument("--port", type=int, required=True, help="Flask 바인딩 포트")
    parser.add_argument("--verbose", action="store_true", help="DEBUG 로그 출력")
    args = parser.parse_args()

    _setup_logger(args.verbose)
    logger.info(f"CCUBar bridge 시작 — 포트 {args.port}, 백엔드 {_HTTP_BACKEND}")
    logger.info("⚠  UNOFFICIAL: 본 서비스는 Anthropic 공식 API가 아닙니다.")

    app.run(host="127.0.0.1", port=args.port, debug=False)
