#!/bin/sh
# Chạy TRƯỚC khi nâng lên bản không còn PHP.
# Exit 0 khi bảng jobs không tồn tại hoặc không còn hàng. Exit 1 khi còn việc đang chờ.
set -eu
url="${DATABASE_URL:?đặt DATABASE_URL tới Postgres hiện tại}"
count=$(psql "$url" -tAc "SELECT CASE WHEN to_regclass('public.jobs') IS NULL THEN 0 ELSE (SELECT COUNT(*) FROM jobs) END")
count=$(printf '%s' "$count" | tr -d '[:space:]')
if [ "$count" = "0" ]; then
  echo "jobs empty"
  exit 0
fi
echo "jobs still has $count rows. Drain them with the previous PHP worker before upgrading." >&2
exit 1
