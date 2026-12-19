#!/usr/bin/env python3
"""Post one-time bookkeeping status comments on the open Wedding Hub issues.

Idempotent via an HTML marker: re-running never duplicates a comment.
Run by .github/workflows/auto-pr-merge.yml on claude/* pushes.
"""

import json
import os
import sys
import urllib.error
import urllib.request

REPO = os.environ.get("GITHUB_REPOSITORY", "thang1834/wedding-hub")
TOKEN = os.environ.get("GH_TOKEN", "")
MARKER = "<!-- bookkeeping-2026-12-20 -->"

COMMENTS = {
    101: (
        "Cập nhật bookkeeping 20/12/2026: phần trong code đã có — PWA cài được "
        "(manifest/service worker/offline), đăng ký push subscription, Web Push "
        "máy chủ (VAPID, ký ES256 RFC 8292, mã hóa RFC 8291), quét QR camera, "
        "khung Tauri 2 `apps/desktop/` + workflow desktop thủ công. "
        "Issue còn mở vì điều kiện bên ngoài: khóa VAPID + thiết bị thật để kiểm "
        "chứng push đầu-cuối, và ứng dụng native ký số/lên store chưa làm. "
        "Chưa deploy production."
    ),
    103: (
        "Cập nhật bookkeeping 20/12/2026: phần trong code đã có — client Zalo OA "
        "gửi tin CS + job đồng bộ thử lại, liên kết thêm-vào-lịch "
        "Google/Outlook/Apple, xuất iCal và kế toán CSV/XML kiểu MISA, cấu hình "
        "adapter che thông tin xác thực. Issue còn mở vì điều kiện bên ngoài: "
        "chưa có token Zalo OA thật nên đồng bộ hai chiều thật chưa kiểm chứng "
        "(trạng thái `configured_unverified`). Chưa deploy production."
    ),
    108: (
        "Cập nhật bookkeeping 20/12/2026: phần trong code đã có — cấu hình "
        "storefront tên miền riêng, máy trạng thái + token xác minh, xác thực "
        "TXT qua DNS-over-HTTPS, định tuyến theo Host. Issue còn mở vì điều "
        "kiện bên ngoài: ACME/TLS chưa nối, luồng dừng trung thực ở "
        "`tls_pending`; cần hạ tầng cấp phát chứng chỉ thật. "
        "Chưa deploy production."
    ),
    110: (
        "Cập nhật bookkeeping 20/12/2026: phần trong code đã có — danh mục đối "
        "tác trăng mật/lưu trú/quà và luồng yêu cầu bảo hiểm khóa cứng đối tác "
        "được cấp phép, không bịa báo giá. Issue còn mở vì điều kiện bên ngoài: "
        "chưa có đối tác bảo hiểm được cấp phép thật để nối báo giá/phát hành. "
        "Chưa deploy production."
    ),
}


def api(method: str, path: str, payload: dict | None = None):
    req = urllib.request.Request(
        f"https://api.github.com/repos/{REPO}{path}",
        method=method,
        data=json.dumps(payload).encode() if payload is not None else None,
        headers={
            "Authorization": f"Bearer {TOKEN}",
            "Accept": "application/vnd.github+json",
            "Content-Type": "application/json",
        },
    )
    try:
        with urllib.request.urlopen(req) as res:
            return res.status, json.loads(res.read() or b"{}")
    except urllib.error.HTTPError as err:
        return err.code, json.loads(err.read() or b"{}")


def main() -> int:
    if not TOKEN:
        print("GH_TOKEN is empty", file=sys.stderr)
        return 1
    for number, text in COMMENTS.items():
        status, comments = api("GET", f"/issues/{number}/comments?per_page=100")
        if status != 200:
            print(f"#{number}: list comments failed HTTP {status}", file=sys.stderr)
            return 1
        if any(MARKER in (c.get("body") or "") for c in comments):
            print(f"#{number}: bookkeeping comment already present, skipping")
            continue
        status, _ = api(
            "POST",
            f"/issues/{number}/comments",
            {"body": f"{MARKER}\n{text}"},
        )
        if status != 201:
            print(f"#{number}: create comment failed HTTP {status}", file=sys.stderr)
            return 1
        print(f"#{number}: bookkeeping comment posted")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
