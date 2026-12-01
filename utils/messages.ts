export type Lang = 'en' | 'fa'

export interface Messages {
  nav: { features: string; how: string; install: string; compat: string; privacy: string }
  hero: { badge: string; title: string; subtitle: string; download: string; github: string; sample: string; note: string }
  features: { title: string; items: { title: string; text: string }[] }
  how: { title: string; steps: { title: string; text: string }[]; tip: string }
  install: {
    title: string
    intro: string
    latest: string
    loading: string
    fallback: string
    tabs: { id: string; label: string; hint: string }[]
    download: string
    verify: string
    portals: string
  }
  compat: {
    title: string
    intro: string
    head: string[]
    rows: string[][]
    note: string
  }
  privacy: { title: string; items: string[] }
  footer: { license: string; changelog: string; issues: string }
  ui: { theme: string; lang: string }
}

export const messages: Record<Lang, Messages> = {
  en: {
    nav: { features: 'Features', how: 'How it works', install: 'Install', compat: 'Compatibility', privacy: 'Privacy' },
    hero: {
      badge: 'Open source · Linux · X11 & Wayland (KDE Plasma)',
      title: 'Typed in the wrong keyboard layout? Fix it with one shortcut.',
      subtitle:
        'Select the text, press a shortcut, and TypeFix replaces it with the same keys typed in the other layout: English to Persian and back.',
      download: 'Download for Linux',
      github: 'View on GitHub',
      sample: 'sghl  →  سلام',
      note: 'Free and open source (MIT). x86_64 packages: AppImage, .deb, .rpm and Arch.',
    },
    features: {
      title: 'What you get',
      items: [
        {
          title: 'One shortcut, any application',
          text: 'Select text anywhere and press the shortcut (Ctrl+Alt+Space by default). The selection is replaced in place.',
        },
        {
          title: 'Both directions, automatically',
          text: 'TypeFix looks at the selected text: English-layout text becomes Persian and Persian-layout text becomes English.',
        },
        {
          title: 'Change the shortcut in a window',
          text: 'A GTK settings window records the new key combination, saves it, and applies it immediately. No config files needed.',
        },
        {
          title: 'Light and dark, English and فارسی',
          text: 'The interface follows your system theme or your choice, uses the #18B0B0 accent, and supports right-to-left Persian.',
        },
        {
          title: 'Tray icon, runs in the background',
          text: 'Closing the window keeps TypeFix running. Open it again or quit from the tray icon.',
        },
        {
          title: 'X11 and Wayland (KDE Plasma)',
          text: 'On Wayland the shortcut goes through the desktop portals, so you can also change it in System Settings.',
        },
        {
          title: 'Optional typing suggestions',
          text: 'On X11 you can turn on suggestions that notify you when a word looks typed in the wrong layout. Off by default.',
        },
        {
          title: 'Private by design',
          text: 'No network access, no telemetry, no stored history. Text is handled in memory only.',
        },
      ],
    },
    how: {
      title: 'How it works',
      steps: [
        { title: 'Select the text', text: 'Highlight the text you typed in the wrong layout, in any application.' },
        { title: 'Press the shortcut', text: 'The default is Ctrl+Alt+Space. You can change it in the settings window.' },
        { title: 'It is replaced', text: 'TypeFix converts the text in memory and pastes it over the selection, then restores your clipboard.' },
      ],
      tip: 'Applications that ignore Shift+Insert cannot be replaced. The paste uses a synthetic Shift+Insert.',
    },
    install: {
      title: 'Install',
      intro: 'Pick the package for your distribution. Verify it with SHA256SUMS from the same release.',
      latest: 'Latest release',
      loading: 'Looking up the latest release…',
      fallback: 'Open the releases page',
      tabs: [
        { id: 'deb', label: 'Debian / Ubuntu', hint: 'sudo apt install ./typefix_VERSION-1_amd64.deb' },
        { id: 'rpm', label: 'Fedora / openSUSE', hint: 'sudo dnf install ./typefix-VERSION-1.x86_64.rpm' },
        { id: 'arch', label: 'Arch Linux', hint: 'sudo pacman -U typefix-VERSION-1-x86_64.pkg.tar.zst' },
        { id: 'appimage', label: 'AppImage', hint: 'chmod +x typefix-VERSION-x86_64.AppImage && ./typefix-VERSION-x86_64.AppImage' },
      ],
      download: 'Download',
      verify: 'Then start TypeFix from your application menu, or run typefix-gui.',
      portals: 'On Wayland, KDE asks for permission the first time (the shortcut, and keyboard input to paste). Accept both.',
    },
    compat: {
      title: 'Compatibility',
      intro: 'TypeFix has been tested by hand on Arch Linux with KDE Plasma (Wayland) and in an Ubuntu-based X11 virtual machine. Other combinations follow from the table but are not tested yet.',
      head: ['Session', 'Shortcut conversion', 'Typing suggestions'],
      rows: [
        ['X11 (any desktop)', 'Supported', 'Supported (opt-in)'],
        ['Wayland, KDE Plasma 6', 'Supported (tested)', 'Not available'],
        ['Wayland, KDE Plasma 5', 'Not supported (no GlobalShortcuts portal)', 'Not available'],
        ['Wayland, GNOME', 'Not supported (no data-control clipboard protocol)', 'Not available'],
      ],
      note: 'X11 needs setxkbmap and both a US and an Iranian (ir) layout configured. GNOME and Fcitx5/IBus backends are planned.',
    },
    privacy: {
      title: 'Privacy and security',
      items: [
        'Typed and selected text is kept in memory only: never logged, stored or sent anywhere.',
        'Shortcut mode only reacts to your one key combination; it does not watch your typing. Typing suggestions are opt-in, X11-only and off by default.',
        'Your clipboard is used for a moment to paste the result, and the previous text is restored afterwards.',
        'No root service, no raw /dev/input access, no uinput. On Wayland the keyboard permission is requested through the desktop portal.',
        'X11 cannot isolate applications from each other, so suggestion mode cannot reliably skip password fields. Keep it off if that matters to you.',
      ],
    },
    footer: { license: 'MIT licensed', changelog: 'Changelog', issues: 'Report an issue' },
    ui: { theme: 'Toggle theme', lang: 'فارسی' },
  },
  fa: {
    nav: { features: 'امکانات', how: 'طرز کار', install: 'نصب', compat: 'سازگاری', privacy: 'حریم خصوصی' },
    hero: {
      badge: 'متن‌باز · لینوکس · X11 و Wayland (‏KDE Plasma)',
      title: 'با چیدمان اشتباه تایپ کردید؟ با یک میان‌بر درستش کنید.',
      subtitle:
        'متن را انتخاب کنید و میان‌بر را بزنید؛ تایپ‌فیکس آن را با همان کلیدها در چیدمان دیگر جایگزین می‌کند: انگلیسی به فارسی و برعکس.',
      download: 'دانلود برای لینوکس',
      github: 'مشاهده در گیت‌هاب',
      sample: 'sghl  →  سلام',
      note: 'رایگان و متن‌باز (MIT). بسته‌های x86_64: ‏AppImage، ‏deb، ‏rpm و Arch.',
    },
    features: {
      title: 'چه چیزی دریافت می‌کنید',
      items: [
        {
          title: 'یک میان‌بر، هر برنامه‌ای',
          text: 'متن را در هر جا انتخاب کنید و میان‌بر (پیش‌فرض Ctrl+Alt+Space) را بزنید. متن همان‌جا جایگزین می‌شود.',
        },
        {
          title: 'هر دو جهت، خودکار',
          text: 'تایپ‌فیکس متن انتخاب‌شده را بررسی می‌کند: متن با چیدمان انگلیسی به فارسی و متن با چیدمان فارسی به انگلیسی تبدیل می‌شود.',
        },
        {
          title: 'تغییر میان‌بر در پنجره',
          text: 'یک پنجرهٔ تنظیمات GTK ترکیب کلید جدید را ضبط، ذخیره و بلافاصله اعمال می‌کند. نیازی به فایل پیکربندی نیست.',
        },
        {
          title: 'روشن و تیره، فارسی و English',
          text: 'رابط از تم سیستم یا انتخاب شما پیروی می‌کند، رنگ اصلی #18B0B0 دارد و چیدمان راست‌به‌چپ فارسی را پشتیبانی می‌کند.',
        },
        {
          title: 'آیکون سینی، اجرا در پس‌زمینه',
          text: 'بستن پنجره تایپ‌فیکس را متوقف نمی‌کند. از آیکون سینی دوباره باز یا خارج شوید.',
        },
        {
          title: 'X11 و Wayland (‏KDE Plasma)',
          text: 'روی Wayland میان‌بر از طریق پورتال‌های دسکتاپ ثبت می‌شود و از تنظیمات سیستم هم قابل تغییر است.',
        },
        {
          title: 'پیشنهاد اختیاری حین تایپ',
          text: 'روی X11 می‌توانید پیشنهادی را روشن کنید که وقتی کلمه‌ای با چیدمان اشتباه تایپ شده باشد اعلان می‌دهد. به‌صورت پیش‌فرض خاموش است.',
        },
        {
          title: 'حریم خصوصی از پایه',
          text: 'بدون دسترسی شبکه، بدون تلمتری و بدون ذخیرهٔ تاریخچه. متن فقط در حافظه پردازش می‌شود.',
        },
      ],
    },
    how: {
      title: 'طرز کار',
      steps: [
        { title: 'متن را انتخاب کنید', text: 'متنی را که با چیدمان اشتباه تایپ کرده‌اید در هر برنامه‌ای هایلایت کنید.' },
        { title: 'میان‌بر را بزنید', text: 'پیش‌فرض Ctrl+Alt+Space است و در پنجرهٔ تنظیمات قابل تغییر است.' },
        { title: 'متن جایگزین می‌شود', text: 'تایپ‌فیکس متن را در حافظه تبدیل می‌کند، روی انتخاب جایگذاری می‌کند و کلیپ‌بورد شما را برمی‌گرداند.' },
      ],
      tip: 'برنامه‌هایی که Shift+Insert را نادیده می‌گیرند جایگزین نمی‌شوند؛ جایگذاری با یک Shift+Insert ساختگی انجام می‌شود.',
    },
    install: {
      title: 'نصب',
      intro: 'بستهٔ مناسب توزیع خود را انتخاب کنید و با SHA256SUMS همان ریلیز بررسی‌اش کنید.',
      latest: 'آخرین ریلیز',
      loading: 'در حال یافتن آخرین ریلیز…',
      fallback: 'باز کردن صفحهٔ ریلیزها',
      tabs: [
        { id: 'deb', label: 'Debian / Ubuntu', hint: 'sudo apt install ./typefix_VERSION-1_amd64.deb' },
        { id: 'rpm', label: 'Fedora / openSUSE', hint: 'sudo dnf install ./typefix-VERSION-1.x86_64.rpm' },
        { id: 'arch', label: 'Arch Linux', hint: 'sudo pacman -U typefix-VERSION-1-x86_64.pkg.tar.zst' },
        { id: 'appimage', label: 'AppImage', hint: 'chmod +x typefix-VERSION-x86_64.AppImage && ./typefix-VERSION-x86_64.AppImage' },
      ],
      download: 'دانلود',
      verify: 'سپس تایپ‌فیکس را از منوی برنامه‌ها اجرا کنید یا typefix-gui را بزنید.',
      portals: 'روی Wayland، KDE بار اول اجازه می‌پرسد (برای میان‌بر و برای ورودی صفحه‌کلید جهت جایگذاری). هر دو را تأیید کنید.',
    },
    compat: {
      title: 'سازگاری',
      intro: 'تایپ‌فیکس با دست روی Arch Linux با KDE Plasma (‏Wayland) و در یک ماشین مجازی X11 مبتنی بر اوبونتو آزموده شده است. ترکیب‌های دیگر طبق جدول انتظار می‌رود اما هنوز آزموده نشده‌اند.',
      head: ['نشست', 'تبدیل با میان‌بر', 'پیشنهاد حین تایپ'],
      rows: [
        ['X11 (هر دسکتاپ)', 'پشتیبانی می‌شود', 'پشتیبانی می‌شود (اختیاری)'],
        ['Wayland با KDE Plasma 6', 'پشتیبانی می‌شود (آزموده شده)', 'ندارد'],
        ['Wayland با KDE Plasma 5', 'پشتیبانی نمی‌شود (پورتال GlobalShortcuts ندارد)', 'ندارد'],
        ['Wayland با GNOME', 'پشتیبانی نمی‌شود (پروتکل data-control کلیپ‌بورد را ندارد)', 'ندارد'],
      ],
      note: 'X11 به setxkbmap و تنظیم‌بودن هر دو چیدمان US و ایرانی (ir) نیاز دارد. بک‌اندهای GNOME و Fcitx5/IBus در برنامه هستند.',
    },
    privacy: {
      title: 'حریم خصوصی و امنیت',
      items: [
        'متن تایپ‌شده و انتخاب‌شده فقط در حافظه می‌ماند: هرگز ثبت، ذخیره یا ارسال نمی‌شود.',
        'حالت میان‌بر فقط به همان یک ترکیب کلید واکنش نشان می‌دهد و تایپ شما را نمی‌پاید. پیشنهاد حین تایپ اختیاری، فقط روی X11 و به‌صورت پیش‌فرض خاموش است.',
        'کلیپ‌بورد شما برای لحظه‌ای برای جایگذاری نتیجه استفاده می‌شود و متن قبلی بعد از آن برمی‌گردد.',
        'بدون سرویس root، بدون دسترسی خام به /dev/input و بدون uinput. روی Wayland اجازهٔ صفحه‌کلید از طریق پورتال دسکتاپ درخواست می‌شود.',
        'X11 نمی‌تواند برنامه‌ها را از هم جدا کند، پس حالت پیشنهاد نمی‌تواند فیلدهای گذرواژه را مطمئن نادیده بگیرد. اگر مهم است، خاموشش نگه دارید.',
      ],
    },
    footer: { license: 'مجوز MIT', changelog: 'فهرست تغییرات', issues: 'گزارش مشکل' },
    ui: { theme: 'تغییر تم', lang: 'English' },
  },
}
