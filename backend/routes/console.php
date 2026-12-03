<?php

use Illuminate\Foundation\Inspiring;
use Illuminate\Support\Facades\Artisan;

Artisan::command('inspire', function () {
    $this->comment(Inspiring::quote());
})->purpose('Display an inspiring quote');

// Nhịp autonomic chạy ở `backend_rs_scheduler` (`schedule:work` → worldos:pulse).
// Không đăng ký lại ở PHP, nếu không mỗi phút tick chạy hai lần.
