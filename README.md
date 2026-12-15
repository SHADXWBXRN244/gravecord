<div align="center">

<img src="docs/media/cover.jpg" alt="Shadowcord — Нативный клиент Discord" width="100%">

# Shadowcord

**Самостоятельный нативный клиент Discord для Windows на Rust (GPUI) со встроенным SOCKS5/HTTP-прокси, 328 локализованными плагинами и селективной оптимизацией памяти.**<br>
Без Electron, Chromium и Node.js в основном интерфейсе, без DLL-инжекторов (Droute / MinHook) и с мгновенным запуском.

<a href="https://github.com/SHADXWBXRN244/shadowcord/releases/latest"><img src="https://img.shields.io/badge/Скачать%20для%20Windows-5865F2?style=for-the-badge&logo=windows&logoColor=white" alt="Скачать Shadowcord для Windows"></a>
<a href="https://t.me/clear_hub"><img src="https://img.shields.io/badge/Telegram-%40clear__hub-26A5E4?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram @clear_hub"></a>

![Release](https://img.shields.io/github/v/release/SHADXWBXRN244/shadowcord?style=flat-square&label=релиз&color=5865F2)
![Downloads](https://img.shields.io/github/downloads/SHADXWBXRN244/shadowcord/total?style=flat-square&label=скачиваний&color=2b2b2b)
![Platform](https://img.shields.io/badge/платформа-Windows%2010%20%2F%2011-2b2b2b?style=flat-square)
![Built with](https://img.shields.io/badge/Rust%20%2B%20GPUI-2b2b2b?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/лицензия-GPL--3.0--or--later-2b2b2b?style=flat-square)

**[Telegram-канал](https://t.me/clear_hub) · [Возможности](#возможности-shadowcord) · [Установка](#установка) · [Настройка прокси](#настройка-прокси) · [Оптимизация памяти](#оптимизация-памяти-и-фона) · [Сборка](#сборка-из-исходников) · [Лицензия](#лицензия)**

</div>

> [!IMPORTANT]
> Новости, свежие сборки и обратная связь — в Telegram-канале [**https://t.me/clear_hub**](https://t.me/clear_hub).

> [!WARNING]
> Shadowcord — неофициальный клиент Discord. Использование сторонних клиентов противоречит условиям обслуживания Discord; вы используете его на свой страх и риск.

---

## Возможности Shadowcord

- **Нативный интерфейс на Rust + GPUI**:
  - Один нативный исполняемый файл без Electron и тяжёлого браузерного движка в основном окне.
  - Полный функционал Discord: серверы, каналы, ЛС, профили, эффекты и рамки профиля, декорированные аватары, быстрый переключатель (`Ctrl+K`), пикеры эмодзи/стикеров/GIF, светлая, тёмная и Midnight темы, Spotify Listen Along.
  - **Голос, видео и Go Live**: E2EE-шифрование звонков (**DAVE**), аппаратное кодирование/декодирование H.264 через D3D11 NV12 и прямой вывод AV1, шумоподавление и эхоподавление.
- **Встроенный сетевой стек с нативным прокси (TCP + UDP)**:
  - **TCP** (REST API, авторизация, Gateway WebSocket, загрузка медиа/CDN, вебхуки, апдейтер) работает через `socks5h://` (DNS на стороне прокси) или `http://` с поддержкой авторизации.
  - **UDP** (голосовые каналы и демонстрация экрана Go Live) работает через встроенный клиент **SOCKS5 `UDP ASSOCIATE`** (`RFC 1928` / `RFC 1929`).
  - **WebView2** (капча, встроенные плееры и Activities) автоматически получает настроенный прокси через `--proxy-server`.
  - Автоматическое переподключение голоса/стрима при перезапуске прокси (`control_closed()`) и опциональный **авто-фоллбэк на прямое соединение (`Fallback to direct`)** для работы вместе с Zapret и аналогичными инструментами.
  - Применение всех сетевых настроек **на лету** без перезапуска и встроенная проверка **TCP + UDP self-test**.
- **328 встроенных плагинов с полной русской локализацией**:
  - Плагины Vencord и Equicord скомпилированы нативно внутри клиента на Rust (по умолчанию выключены).
  - Полный перевод описаний, параметров, тегов и разделов **Плагины / Резервные копии** на русский язык с двуязычным поиском (**RU + EN**, нормализация `ё` → `е`).
- **Редактор тем, магазин тем, QuickCSS и обои**:
  - Встроенный **магазин тем** (`betterdiscord.app/themes` и GitHub) с поиском, предпросмотром и установкой в один клик.
  - Поддержка `.theme.css` с диска или по HTTPS URL (`@import`, `var()`, `calc()`, `color-mix()`, ClearVision V7) с трансляцией в нативные токены `dc_tokens`.
  - Загрузка **собственных фоновых изображений** с кадрированием, масштабом, регулировкой затемнения (%) и редактором **QuickCSS**.
- **Встроенный Questify и улучшенный режим стримера**:
  - Автовыполнение заданий Discord (Orbs) на русском языке с настройкой уведомлений, громкостью и тестом звука.
  - Удобный баннер режима стримера с кнопкой **«Не включать при OBS»**, позволяющей навсегда отключить автовключение.
- **Полный русский поиск по настройкам**:
  - Поиск работает как по русским, так и по английским названиям разделов и параметров.

---

## Оптимизация памяти и фона

- **Мгновенный отклик после сворачивания**: исправлено пробуждение VSync-потока GPUI при восстановлении окна из свёрнутого или скрытого состояния, а уход в фоновый режим защищён от ложных срабатываний при коротком переключении фокуса.
- **Селективная выгрузка (Tiered Memory Release)**:
  - **Горячий видимый UI сохраняется в памяти**: активный открытый канал, видимые аватары участников, неймплейты и текстуры главного окна остаются готовыми к отрисовке, чтобы разворачивание происходило без задержек.
  - **Тяжёлые и редкие ресурсы выгружаются**: внеэкранные декодированные изображения, GIF-лупы, превью Go Live, неактивные видеодекодеры, превью тем/магазина, звуковые кэши и закрытые каналы с неактивными списками участников при длительном простое.
  - Плюс единый Tokio-рантайм `shadowcord-net`, фоновый `heap_trim` (`HeapOptimizeResources`) и отключение тиков анимаций в неактивном окне.

---

## Установка

Скачайте нужную сборку со страницы [**Releases**](https://github.com/SHADXWBXRN244/shadowcord/releases/latest) или следите за анонсами в [**Telegram @clear_hub**](https://t.me/clear_hub):

1. **Установщик (`shadowcord-setup.exe`)** — стандартная установка на Windows с автоматическими обновлениями (проверяются Ed25519-подписью).
2. **Портативная версия (`shadowcord-portable.zip`)** — распакуйте в любую папку и запускайте `shadowcord.exe` (рядом должна находиться папка `app`).

> [!NOTE]
> Автоматические обновления приходят **только на прямую установку** через `shadowcord-setup.exe`. Портативная версия (`shadowcord-portable.zip`) не обновляется автоматически.

---

## Настройка прокси

Клиент работает с любым локальным или удалённым **SOCKS5** / **HTTP** прокси (**v2rayN**, **NekoBox**, **Clash Verge**, **sing-box** на `127.0.0.1:<порт>`):

1. Откройте **Proxy** прямо на экране входа или перейдите в **Настройки → Proxy**.
2. Включите **Enable Proxy**, выберите **SOCKS5** (рекомендуется — поддерживает голос и Go Live по UDP) или **HTTP** (только TCP).
3. Укажите хост и порт (например, `127.0.0.1` и `20808`), при необходимости логин и пароль.
4. Нажмите **Test Connection** для проверки **TCP** и **UDP ASSOCIATE**.
5. Нажмите **Save & Apply** — настройки применятся мгновенно без перезапуска.

> [!TIP]
> Для работы голосовых каналов и Go Live через SOCKS5 в настройках вашего прокси-клиента должен быть включён **UDP forwarding**.

---

## Сборка из исходников

Требования: Windows 10/11 x64, Rust, Visual Studio Build Tools (MSVC + Windows SDK), LLVM (`LIBCLANG_PATH`), NASM и Git.

```powershell
git clone https://github.com/SHADXWBXRN244/shadowcord.git
cd shadowcord

git clone https://github.com/zed-industries/zed vendor/zed
git -C vendor/zed checkout b5cd310b3b54dfc659fcc06453e6358843dfe216
git -C vendor/zed apply ..\..\patches\gpui.patch

cargo xtask package
```

Готовые файлы (`shadowcord-setup.exe`, `shadowcord.exe` и папка `app`) появятся в каталоге `../gravecord-dist`.

---

## Лицензия

- Распространяется под лицензией **GPL-3.0-or-later** (подробнее в [LICENSE](LICENSE)).
- Сообщество и обновления: [**https://t.me/clear_hub**](https://t.me/clear_hub)
