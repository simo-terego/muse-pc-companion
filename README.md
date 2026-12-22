# Muse PC Companion

تطبيق سطح مكتب خفيف بـ **Rust + Tauri** للينكس، على شكل Antigravity / OpenCode ولكن على قياس مشاريع سيمو:
الهضرة مع Muse، حالة المشاريع والمنافذ، معاينة الموقع، اللوغات، وفرق Git، وأزرار تشغيل/إيقاف مسموحة فقط.

A lightweight Linux desktop companion (Rust + Tauri): chat with Muse in its own
window, project/port status, local preview, logs, git diff stat, and allowlisted
start/stop actions. No ports are opened to the internet and the Muse window gets
no Tauri IPC access (capabilities are scoped to the main window only).

## شنو فيه دابا (v0.1)

- زر «هضر مع Muse» كيفتح muse.ai في المتصفح ديالك (أخف بزاف من نافذة مدمجة على PC بـ7GB RAM)
- المشاريع: لمسة (Medusa)، Marketplace، Jemla en ligne (COD)، Squidlux — بالمجلدات الحقيقية على PC — واش المجلد موجود، المنافذ محلولة ولا لا، فرع Git وعدد التغييرات
- معاينة محلية (localhost) للمشروع المختار، كتحمل غير ملي تكليكي عليها باش يبقى التطبيق خفيف
- لوغات لمسة، و `git diff --stat` لأي مشروع
- تشغيل/إيقاف لمسة بالسكريبتات الموجودة أصلاً (`~/start-medusa-3d.sh` / `~/stop-medusa-3d.sh`) — غير هاد الأفعال المسموحة، حتى شي كوموند حرة ما كاينة
- حالة جلسة الشاشة (Wayland/X11) — التحكم بالفأرة والكيبورد ماشي في v0.1، كيحتاج صلاحيات وموافقة كل جلسة

## التجربة على PC (Ubuntu)

```bash
cd ~
git clone https://github.com/simo-terego/muse-pc-companion.git
cd muse-pc-companion
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev pkg-config build-essential
npm install
npm run dev
```

للبناء النهائي (`.deb` / AppImage):

```bash
npm run build
```

## ملاحظات

- المشاريع معرفة في `src-tauri/src/lib.rs` في `PROJECTS` — بدّل المجلدات والمنافذ على حساب PC ديالك.
- التطبيق ما كيخزن حتى باسوورد وما كيفتح حتى منفذ. الوصول عن بعد كيبقى بـ Tailscale + SSH كما هو.
- «العقل» ديال Muse ماشي داخل التطبيق: خاص إنترنت وتسجيل دخول، والهضرة هي نفس Muse بنفس الذاكرة.
