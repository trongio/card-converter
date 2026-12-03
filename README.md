<img src="assets/icon/icon-256.png" width="96" align="right" alt="">

# card-converter

[ქართული](#ქართული) | [English](#english)

| Dark | Light |
|---|---|
| ![dark](docs/screenshot-dark.png) | ![light](docs/screenshot-light.png) |

Live result while typing:

![live typing](docs/screenshot-live.png)

---

## ქართული

ბარათის ნომრის გადამყვანი: USB RFID რიდერის მიერ აკრეფილ ნომერს გადაიყვანს იმ ნომრად, რომელსაც კარის კონტროლერი იყენებს (და პირიქით). ერთი პატარა ფაილია (Windows-ზე დაახლოებით 8 MB), ინსტალაცია არ სჭირდება, ვიდეობარათი და OpenGL არ სჭირდება (მუშაობს Remote Desktop-ითაც). მუშაობს Windows-სა და Linux-ზე, ღია და მუქი თემით სისტემის მიხედვით.

### გამოყენება

1. გახსენით პროგრამა. ველი „USB რიდერის ნომერი“ ყოველთვის აქტიურია.
2. მიადეთ ბარათი რიდერს. რიდერი აკრეფს ნომერს და დააჭერს Enter-ს.
3. დიდი ციფრებით გამოჩნდება **კონტროლერის ნომერი** და ავტომატურად დაკოპირდება ბუფერში (Ctrl+V-ით ჩასვით კონტროლერის პროგრამაში). ქვემოთ ჩანს რიდერის ნომერი, HEX, ობიექტის კოდი და ბარათის ნომერი. თითოეულს აქვს ღილაკი „კოპირება“.
4. ნომრის ხელით აკრეფაც შეიძლება: შედეგი ჩანს აკრეფისთანავე, Enter კი მას ისტორიაში ინახავს და აკოპირებს. საპირისპირო ველიც აკრეფისთანავე გადაჰყავს.
5. **საპირისპირო მიმართულება**: ქვედა ველში ჩაწერეთ კონტროლერის ნომერი (მაგ. `9207192`) ან HEX (მაგ. `8C7D98`) და დააჭირეთ Enter-ს ან ღილაკს „გადაყვანა“. მიიღებთ ნომერს, რომელსაც USB რიდერი აკრეფდა. თუ HEX მხოლოდ ციფრებისგან შედგება, დაუწერეთ `0x` (მაგ. `0x123456`), თორემ ათობითად წაიკითხება.
6. **ისტორია**: ამ სესიის ყველა გადაყვანა სიაშია (უახლესი ზემოთ). ნომერზე დაჭერა მას აკოპირებს. „CSV ექსპორტი“ ინახავს სიას ფაილად, რომელიც Excel-ში იხსნება (Windows-ზე გეკითხებათ სად შეინახოს, Linux-ზე ინახება საქაღალდეში Documents). პროგრამის დახურვისას ისტორია იშლება.
7. ენა: ზედა მარჯვენა ღილაკი (English / ქართული). არჩევანი დაიმახსოვრება.

**გაფრთხილებები** (შედეგი წითლად ჩანს და ბუფერში **არ** კოპირდება):

- 6-ზე ნაკლები ციფრი: რიდერი ბარათის ნომერს 5 ციფრამდე ავსებს ნულებით, ამიტომ ობიექტის კოდი ვერ დადგინდა.
- ობიექტის კოდი 255-ზე მეტია ან ბარათის ნომერი 65535-ზე მეტია: Wiegand 26 ბარათზე ეს შეუძლებელია, ნომერი სავარაუდოდ არასწორად წაიკითხა.

### Windows-ზე გაშვება

1. გახსენით [Releases](https://github.com/trongio/card-converter/releases) და ჩამოტვირთეთ `card-converter-windows-x86_64.exe`.
2. შეინახეთ სადმე (მაგ. სამუშაო მაგიდაზე) და გაუშვით ორმაგი დაჭერით.
3. თუ Windows-მა აჩვენა „Windows protected your PC“: დააჭირეთ **More info** და შემდეგ **Run anyway** (ფაილი ციფრულად ხელმოწერილი არ არის).

### Linux-ზე გაშვება

```sh
chmod +x card-converter-linux-x86_64
./card-converter-linux-x86_64
```

### წესი

USB რიდერი (keyboard wedge) კრეფს ათობით რიცხვს N = ობიექტის კოდი + ბარათის ნომერი 5 ციფრამდე ნულებით შევსებული, შემდეგ Enter.

```
კონტროლერის ნომერი = ობიექტის კოდი × 65536 + ბარათის ნომერი
```

ეს არის Wiegand 26: 1 ბაიტი ობიექტის კოდი (0-255), 2 ბაიტი ბარათის ნომერი (0-65535). HEX იგივე 3 ბაიტია.

| რიდერი | ობიექტი | ბარათი | კონტროლერი | HEX |
|---|---|---|---|---|
| 14032152 | 140 | 32152 | 9207192 | 8C7D98 |
| 7062008 | 70 | 62008 | 4649528 | 46F238 |
| 14130003 | 141 | 30003 | 9270579 | 8D7533 |

ჯერ დაუდასტურებელია: ავსებს თუ არა რიდერი 10000-ზე ნაკლებ ბარათის ნომერს 5 ციფრამდე (მაგ. 140 / 123 → `14000123`). პროგრამა ასე ვარაუდობს. შეამოწმეთ ასეთი ბარათით და თუ შედეგი არ ემთხვევა, გვაცნობეთ.

### აწყობა

იხილეთ [Build](#build) ქვემოთ (ბრძანებები ერთნაირია).

---

## English

Card number converter: turns the number a USB RFID reader types into the number the door controller uses, and back. One small file (about 8 MB on Windows), no installer, no graphics card or OpenGL needed (works over Remote Desktop). Runs on Windows and Linux, light or dark following the system theme.

### How to use

1. Open the program. The "USB reader number" field always has focus.
2. Hold a card to the reader. The reader types the number and presses Enter.
3. The **controller number** appears in large digits and is copied to the clipboard automatically (paste with Ctrl+V into the controller software). Reader number, hex, facility code and card number are shown below it. Each has its own Copy button.
4. You can also type a number by hand: the result updates live while you type, and Enter saves it to the history and copies it. The reverse field converts live too.
5. **Reverse direction**: type a controller number (e.g. `9207192`) or hex (e.g. `8C7D98`) into the lower field and press Enter or "Convert". You get the number the USB reader would type. A hex value made of digits only needs the `0x` prefix (e.g. `0x123456`), otherwise it is read as decimal.
6. **History**: every conversion of this session is listed, newest first. Click a number to copy it. "Export CSV" saves the list as a file that opens in Excel (Windows asks where to save it, Linux saves it in Documents). The history is cleared when the program closes.
7. Language: the top right button (English / ქართული). The choice is remembered.

**Warnings** (the result turns red and is **not** copied):

- Fewer than 6 digits: the reader pads the card number to 5 digits, so the facility code cannot be read.
- Facility above 255 or card above 65535: not possible on a Wiegand 26 card, the number was probably misread.

### Running on Windows

1. Open [Releases](https://github.com/trongio/card-converter/releases) and download `card-converter-windows-x86_64.exe`.
2. Save it anywhere (for example the desktop) and double-click it.
3. If Windows shows "Windows protected your PC": click **More info**, then **Run anyway** (the file is not code-signed).

### Running on Linux

```sh
chmod +x card-converter-linux-x86_64
./card-converter-linux-x86_64
```

Needs an X11 session or XWayland (the default on GNOME and KDE Wayland) and the usual desktop libraries (fontconfig, xkbcommon-x11).

### The rule

The USB reader (keyboard wedge) types decimal N = facility code followed by the card number zero-padded to 5 digits, then Enter.

```
controller number = facility × 65536 + card
```

This is Wiegand 26: 1 byte facility (0-255), 2 bytes card (0-65535). Hex is the same 3 bytes.

| Reader | Facility | Card | Controller | Hex |
|---|---|---|---|---|
| 14032152 | 140 | 32152 | 9207192 | 8C7D98 |
| 7062008 | 70 | 62008 | 4649528 | 46F238 |
| 14130003 | 141 | 30003 | 9270579 | 8D7533 |

Not yet confirmed: whether the reader pads card numbers below 10000 to 5 digits (e.g. 140 / 123 → `14000123`). The program assumes it does. Check with such a card and report if the result does not match.

### Build

Rust (stable) and [Slint](https://slint.dev) with the software renderer and the Fluent style.

```sh
# Debian/Ubuntu build dependencies
sudo apt install libfontconfig1-dev libxkbcommon-dev gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu

cargo test --release                                   # conversion, CSV and text tests
cargo build --release                                  # Linux: target/release/card-converter
cargo build --release --target x86_64-pc-windows-gnu   # Windows: target/x86_64-pc-windows-gnu/release/card-converter.exe
```

The release profile is size-tuned (`opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped). `cargo build --release --features gpu` adds the optional OpenGL renderer (femtovg).

`CARD_CONVERTER_THEME=dark` or `light` overrides the system theme (used for the screenshots).

Releases: pushing a tag `v*` runs `.github/workflows/build.yml`, which tests, builds both binaries on Ubuntu 22.04 (Windows cross-compiled with mingw) and attaches them to a GitHub release.

### Layout

- `src/card.rs`: the conversion and its tests (field vectors, bounds, reverse).
- `src/main.rs`: app logic, clipboard, history, CSV; `src/i18n.rs`: Georgian and English text.
- `ui/app.slint`: the window.
- `assets/fonts/`: the embedded fonts; `tools/make-fonts.py` rebuilds them (`uv run tools/make-fonts.py /usr/share/fonts/truetype/noto path/to/fa-solid-900.woff2`).
- `assets/icon/`: the app icon (window, taskbar, and embedded in the `.exe` by `build.rs`).

### Size

About 8 MB on Windows and 10 MB on Linux. Roughly half of that is the Unicode line-breaking data built into Slint's text engine, which cannot be switched off.

### Licences

- Fonts: "Card Sans" (Noto Sans and Noto Sans Georgian, with arrows from Noto Sans Symbols) and "Card Mono" (Noto Sans Mono), subset and renamed, SIL Open Font License 1.1, see `assets/fonts/OFL.txt`. They are embedded so Georgian renders on any Windows PC.
- Icons: [Font Awesome Free](https://fontawesome.com) 7.3.1 solid, subset into "Card Icons" (font: SIL OFL 1.1, renamed because "Font Awesome" is a Reserved Font Name; icons: CC BY 4.0), see `assets/fonts/FontAwesome-LICENSE.txt`.
- App icon: own artwork in `assets/icon/` (rebuild with `uv run tools/make-icon.py`).
- The UI uses [Slint](https://slint.dev) under its Royalty-free Desktop licence, which asks for the "Made with Slint" attribution shown in the window footer.
