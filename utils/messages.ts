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
    nav: { features: 'Features', how: 'Guide', install: 'Install', compat: 'Compatibility', privacy: 'Privacy' },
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
      title: 'Guide',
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
    nav: { features: 'قابلیت‌ها', how: 'راهنما', install: 'نصب', compat: 'سازگاری', privacy: 'حریم خصوصی' },
    hero: {
      badge: 'متن‌باز · لینوکس · X11 و Wayland (KDE Plasma)',
      title: 'اصلاح متن تایپ‌شده با چیدمان نادرست، تنها با یک میان‌بر',
      subtitle:
        'متن مورد نظر را انتخاب کنید و میان‌بر را فشار دهید. تایپ‌فیکس همان متن را با کلیدهای یکسان در چیدمان دیگر جایگزین می‌کند؛ از انگلیسی به فارسی و بالعکس.',
      download: 'دریافت برای لینوکس',
      github: 'مشاهده در گیت‌هاب',
      sample: 'sghl  →  سلام',
      note: 'رایگان و متن‌باز (MIT). بسته‌های x86_64: ‏AppImage، ‏deb، ‏rpm و Arch.',
    },
    features: {
      title: 'قابلیت‌ها',
      items: [
        {
          title: 'یک میان‌بر برای تمام برنامه‌ها',
          text: 'متن را در هر برنامه‌ای انتخاب کنید و میان‌بر (پیش‌فرض Ctrl+Alt+Space) را فشار دهید. متن در همان محل جایگزین می‌شود.',
        },
        {
          title: 'تشخیص خودکار جهت تبدیل',
          text: 'جهت تبدیل بر اساس متن انتخاب‌شده تعیین می‌شود: متن انگلیسی به فارسی و متن فارسی به انگلیسی تبدیل می‌گردد.',
        },
        {
          title: 'تغییر میان‌بر از طریق پنجرهٔ تنظیمات',
          text: 'ترکیب کلید جدید در پنجرهٔ تنظیمات ضبط، ذخیره و بلافاصله اعمال می‌شود. ویرایش فایل پیکربندی لازم نیست.',
        },
        {
          title: 'تم روشن و تیره، رابط فارسی و انگلیسی',
          text: 'رابط کاربری از تم سیستم یا انتخاب شما پیروی می‌کند و از چیدمان راست‌به‌چپ پشتیبانی می‌نماید.',
        },
        {
          title: 'اجرا در پس‌زمینه با آیکون سینی',
          text: 'با بستن پنجره، برنامه در پس‌زمینه فعال می‌ماند. از طریق آیکون سینی می‌توانید پنجره را بازگشایی یا برنامه را خاتمه دهید.',
        },
        {
          title: 'پشتیبانی از X11 و Wayland',
          text: 'در Wayland (محیط KDE Plasma) میان‌بر از طریق پورتال‌های دسکتاپ ثبت می‌شود و از تنظیمات سیستم نیز قابل تغییر است.',
        },
        {
          title: 'پیشنهاد اختیاری هنگام تایپ',
          text: 'در X11 می‌توانید قابلیت پیشنهاد را فعال کنید تا هنگام تشخیص کلمه‌ای با چیدمان نادرست، اعلانی نمایش داده شود. این قابلیت به‌طور پیش‌فرض غیرفعال است.',
        },
        {
          title: 'حفظ حریم خصوصی',
          text: 'بدون دسترسی به شبکه، بدون جمع‌آوری اطلاعات و بدون ذخیرهٔ تاریخچه. متن تنها در حافظه پردازش می‌شود.',
        },
      ],
    },
    how: {
      title: 'راهنما',
      steps: [
        { title: 'انتخاب متن', text: 'متنی را که با چیدمان نادرست تایپ شده است، در هر برنامه‌ای انتخاب نمایید.' },
        { title: 'فشردن میان‌بر', text: 'میان‌بر پیش‌فرض Ctrl+Alt+Space است و از پنجرهٔ تنظیمات قابل تغییر می‌باشد.' },
        { title: 'جایگزینی متن', text: 'متن در حافظه تبدیل و بر روی متن انتخاب‌شده جایگذاری می‌شود و محتوای قبلی کلیپ‌بورد بازگردانده می‌شود.' },
      ],
      tip: 'برنامه‌هایی که کلید Shift+Insert را نادیده می‌گیرند، امکان جایگزینی متن را ندارند؛ جایگذاری با یک Shift+Insert ساختگی انجام می‌شود.',
    },
    install: {
      title: 'نصب',
      intro: 'بستهٔ متناسب با توزیع خود را انتخاب کنید و صحت آن را با فایل SHA256SUMS همان نسخه بررسی نمایید.',
      latest: 'آخرین نسخه',
      loading: 'در حال دریافت اطلاعات آخرین نسخه…',
      fallback: 'مشاهدهٔ صفحهٔ نسخه‌ها',
      tabs: [
        { id: 'deb', label: 'Debian / Ubuntu', hint: 'sudo apt install ./typefix_VERSION-1_amd64.deb' },
        { id: 'rpm', label: 'Fedora / openSUSE', hint: 'sudo dnf install ./typefix-VERSION-1.x86_64.rpm' },
        { id: 'arch', label: 'Arch Linux', hint: 'sudo pacman -U typefix-VERSION-1-x86_64.pkg.tar.zst' },
        { id: 'appimage', label: 'AppImage', hint: 'chmod +x typefix-VERSION-x86_64.AppImage && ./typefix-VERSION-x86_64.AppImage' },
      ],
      download: 'دریافت',
      verify: 'پس از نصب، برنامه را از منوی برنامه‌ها اجرا کنید یا دستور typefix-gui را وارد نمایید.',
      portals: 'در Wayland، محیط KDE برای نخستین بار مجوز می‌خواهد (ثبت میان‌بر و ارسال ورودی صفحه‌کلید برای جایگذاری). هر دو مجوز را تأیید نمایید.',
    },
    compat: {
      title: 'سازگاری',
      intro: 'تایپ‌فیکس به‌صورت دستی بر روی Arch Linux با KDE Plasma (Wayland) و در یک ماشین مجازی X11 مبتنی بر اوبونتو آزمایش شده است. سایر ترکیب‌ها مطابق جدول زیر انتظار می‌رود، اما هنوز آزمایش نشده‌اند.',
      head: ['نشست', 'تبدیل با میان‌بر', 'پیشنهاد هنگام تایپ'],
      rows: [
        ['X11 (همهٔ محیط‌های دسکتاپ)', 'پشتیبانی می‌شود', 'پشتیبانی می‌شود (اختیاری)'],
        ['Wayland با KDE Plasma 6', 'پشتیبانی می‌شود (آزمایش‌شده)', 'در دسترس نیست'],
        ['Wayland با KDE Plasma 5', 'پشتیبانی نمی‌شود (فاقد پورتال GlobalShortcuts)', 'در دسترس نیست'],
        ['Wayland با GNOME', 'پشتیبانی نمی‌شود (فاقد پروتکل data-control)', 'در دسترس نیست'],
      ],
      note: 'X11 به ابزار setxkbmap و پیکربندی هر دو چیدمان US و ایرانی (ir) نیاز دارد. پشتیبانی از GNOME و یکپارچگی با Fcitx5/IBus در برنامهٔ توسعه است.',
    },
    privacy: {
      title: 'حریم خصوصی و امنیت',
      items: [
        'متن تایپ‌شده و متن انتخاب‌شده تنها در حافظه نگهداری می‌شود و هرگز ثبت، ذخیره یا ارسال نمی‌گردد.',
        'حالت میان‌بر فقط به همان یک ترکیب کلید واکنش نشان می‌دهد و تایپ شما را رصد نمی‌کند. پیشنهاد هنگام تایپ اختیاری، مختص X11 و به‌طور پیش‌فرض غیرفعال است.',
        'کلیپ‌بورد برای لحظه‌ای جهت جایگذاری نتیجه به‌کار می‌رود و محتوای قبلی آن پس از اتمام بازگردانده می‌شود.',
        'هیچ سرویس با دسترسی root، دسترسی مستقیم به /dev/input یا uinput استفاده نمی‌شود. در Wayland مجوز صفحه‌کلید از طریق پورتال دسکتاپ درخواست می‌گردد.',
        'X11 امکان جداسازی برنامه‌ها از یکدیگر را فراهم نمی‌کند؛ بنابراین حالت پیشنهاد نمی‌تواند فیلدهای گذرواژه را به‌طور قطعی نادیده بگیرد. در صورت اهمیت این موضوع، آن را غیرفعال نگه دارید.',
      ],
    },
    footer: { license: 'منتشرشده با مجوز MIT', changelog: 'تاریخچهٔ تغییرات', issues: 'گزارش مشکل' },
    ui: { theme: 'تغییر تم', lang: 'English' },
  },
}
