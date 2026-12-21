Русская копия файла research-sheet-bending.md. Основная версия — английская.

# Гибка листового металла: формулы, K-факторы, радиусы, толщины проката, форматы библиотек САПР

Метки: [fetched] = страница открыта, утверждение там видно; [snippet] = видно только в результате поиска; [memory] = собственные знания, не проверены. Сам стандарт DIN 6935 платный и НЕ открывался; содержание DIN взято из вторичных страниц и сверено только арифметикой.
Обозначения: s = t = толщина, r = внутренний радиус, alpha = угол гиба (поворота) = 180 град - beta, beta = угол раскрытия между полками.

## 1. Формулы

**Общий метод (K-фактор)** [fetched] https://www.thefabricator.com/thefabricator/article/bending/k-factors-y-factors-and-press-brake-bending-precision и https://syntaxflow.io/de/metall/blechabwicklung/ (оба согласуются):
- BA = alpha[рад] * (r + K*s)   (страница fabricator записывает это в градусах с pi/180)   (BA — припуск на гиб, длина дуги нейтрального слоя)
- OSSB = tan(alpha/2) * (r + s)   (внешний отступ, outside setback)
- BD = 2*OSSB - BA   (вычет на гиб, bend deduction)
- Длина развёртки = сумма внешних длин полок - BD на каждый гиб.
- Вариант с Y-фактором: BA = (pi/2 * r + Y*s) * alpha/90, откуда Y = K*pi/2 [fetched, страница fabricator; само тождество — [memory]].
- Определение K: расстояние нейтральной оси от внутренней поверхности, делённое на толщину [fetched] https://users.metu.edu.tr/sonmez/MECH%20114/Sheet%20Metal%20Work.pdf и https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-RULES-REF.htm.
- Действует для любого alpha < 180 град; OSSB расходится на 180 град [fetched, syntaxflow].

**Метод DIN 6935** [fetched] https://nova-os.de/technik/biegen-gestreckte-laenge/ и https://taupitz.com/wiki/gestreckte-laenge-rechner/:
- L = a + b + ... + v_1 + v_2 + ...  (a, b = внешние размеры полок, v = компенсационное значение на каждый гиб, отрицательное)
- alpha <= 90 град: v = pi*alpha/180 * (r + k*s/2) - 2*(r + s)
- alpha > 90 град (до 165 град): v = pi*alpha/180 * (r + k*s/2) - 2*(r + s)*tan(alpha/2)  [taupitz]
- v считается пренебрежимо малым при beta > 165 град (то есть alpha < 15 град) [fetched, https://de.wikipedia.org/wiki/Biegeverk%C3%BCrzung и PDF cad.de https://ww3.cad.de/foren/ubb/uploads/Lenzcad/Blechbiegen.pdf]. Taupitz обозначает свои диапазоны неоднозначно (названия углов перемешаны); форма с tan математически та же, что BD выше при K = k/2, поэтому CADaster должен просто использовать общие формулы BA/OSSB для любого угла. Эта эквивалентность — мой собственный вывод, проверенный на примере nova-os ниже.
- k = 0.65 + 0.5*lg(r/s) при r/s <= 5; k = 1 при r/s > 5 [fetched, nova-os, taupitz, syntaxflow согласуются]. Названо не зависящим от материала [fetched, nova-os].
- Проверка на примере [fetched, nova-os]: s=2, r=2, k=0.65 -> v = -3.84 мм. Я пересчитал pi/2*(2+0.65) - 8 = -3.84. Верно.

**Одинаковы ли K и k?** Нет. В DIN k помещает нейтральное волокно на k*s/2 от внутренней стороны, в ANSI K — на K*s. Значит K = k/2 [fetched, taupitz, syntaxflow, таблица cad.de: внутри 0/0, половина толщины 1 против 0.5, снаружи 2 против 1; Creo говорит, что DIN относится к T/2 https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Modules/SheetMetal_adm_allow.html]. SolidWorks использует соглашение ANSI [fetched, PDF cad.de].

| r/s | DIN k | K = k/2 |
|---|---|---|
| 0.5 | 0.50 | 0.25 |
| 1 | 0.65 | 0.325 |
| 2 | 0.80 | 0.40 |
| 3 | 0.89 | 0.44 |
| 5 | 1.00 | 0.50 |
[fetched] https://syntaxflow.io/de/metall/blechabwicklung/ (taupitz округляет r/s=1 до 0.33).

**Расхождение:** https://kemmeredelstahl.de/blech-biegen-tabelle.html [fetched] использует фиксированный K = 0.29 (k = 0.58) для всех толщин/материалов при r = s, что даёт v = -1.97 мм при s = 1, против -1.92 мм по формуле DIN (таблица nova-os). Разница около 0.05 мм на гиб на мм толщины. Оба — «немецкая практика».

## 2. Типичные значения K-фактора

Практическое правило [fetched] https://www.thefabricator.com/thefabricator/article/bending/analyzing-the-k-factor-in-sheet-metal-bending-part-ii: K = 0.33 при r < 2s, 0.5 при r > 2s; среднее 0.4468 (значение «0.446» по умолчанию во многих программах САПР [fetched, страница fabricator о K/Y]); K обычно между 0.3 и 0.5.

Таблица метод/материал, одинаковые числа на двух сайтах (METU подписывает Soft/Medium/Hard; Xometry подписывает мягкий Al / средний Al / твёрдая сталь; источник, вероятно, один общий, а не независимое подтверждение) [fetched] https://users.metu.edu.tr/sonmez/MECH%20114/Sheet%20Metal%20Work.pdf, https://www.xometry.com/resources/sheet/how-to-avoid-an-out-of-spec-angle-bend-in-sheet-metal/:

| Метод | r | мягкий | средний | твёрдый |
|---|---|---|---|---|
| Air (свободная гибка) | 0..s | 0.33 | 0.38 | 0.40 |
| Air | s..3s | 0.40 | 0.43 | 0.45 |
| Air | >3s | 0.50 | 0.50 | 0.50 |
| Bottoming (гибка с поджатием до дна матрицы) | 0..s | 0.42 | 0.44 | 0.46 |
| Bottoming | s..3s | 0.46 | 0.47 | 0.48 |
| Bottoming | >3s | 0.50 | 0.50 | 0.50 |
| Coining (чеканка) | 0..s | 0.38 | 0.41 | 0.44 |
| Coining | s..3s | 0.44 | 0.46 | 0.47 |
| Coining | >3s | 0.50 | 0.50 | 0.50 |

Другие данные:
- Protolabs: около 0.33 air, 0.42 bottom при r < s, растёт до 0.5; более твёрдый материал повышает K [fetched] https://protolabs.com/resources/design-tips/the-basics-of-bend-radii-in-sheet-metal.
- Часть II у fabricator говорит, что bottoming повышает K примерно на 15 % по сравнению с air, а coining понижает его относительно bottoming [fetched, URL выше]. Таблица выше согласна, что bottoming > air, но показывает coining ВЫШЕ air и НИЖЕ bottoming, так что «coining понижает K» верно только относительно bottoming. Явное расхождение в формулировках; числа в таблице конкретнее.
- FreeCAD mild_steel.csv: K = 0.40 для s = 1..6 мм, 0.35 для 8 и 10, 0.30 для 15 [fetched] https://raw.githubusercontent.com/shaise/FreeCAD_SheetMetal/master/MDS/mild_steel.csv. Это ключ по толщине, а не по r/s.
- Creo Elements/Direct: фиксированный K = 0.4 по умолчанию, если не задан [fetched, ссылка PTC выше]; таблицы Machinery's Handbook для 90 градусов K = 0.35 / 0.41 / 0.45 для мягкой латуни-меди / твёрдой латуни-мягкой стали-алюминия / твёрдой меди-холоднокатаной стали [fetched] https://support.ptc.com/help/creo/creo_pma/r9.0/usascii/sheetmetal/sheetmetaldesign/About_Bend_Tables.html.
- Отдельные таблицы для нержавеющей стали, алюминия и стали с измеренным K: в первичном источнике не найдены. В PDF cad.de есть таблицы припусков на гиб для DC01, AlMg1, 1.4301, но значения не удалось извлечь [fetched] https://ww3.cad.de/foren/ubb/uploads/user/Blechkonstruktionen[1].pdf.

## 3. Минимальный внутренний радиус, связь с раскрытием V-матрицы

- Нержавеющая сталь, Edelstahl Rostfrei MB 822 [fetched] https://www.edelstahl-rostfrei.de/fileadmin/user_upload/ISER/downloads/MB_822.pdf: аустенитные (в том числе 1.4301) до 3 мм: r = 0 (как напечатано; относиться с осторожностью), свыше 3 мм: 0.5*s; ферритные/дуплексные: 1*s до 3 мм, 2*s свыше. Ферритные: планировать около 5 град пружинения при 90 град.
- Мягкая сталь S235 / DC01: числовые минимальные радиусы по толщине НЕ найдены (значение DIN EN 10025-2 — картинка) [fetched] https://www.feuerverzinken.com/wissen/arbeitsblaetter/d-fertigungsanforderungen/d3-fachgerechtes-umformen.pdf. Рабочее значение по умолчанию r = 1*s для пластичных сталей, ниже 1*s сверить с цехом [fetched] https://www.thefabricator.com/thefabricator/article/shopmanagement/what-to-know-about-sheet-metal-bend-radius-and-minimum-flange.
- AlMg3 = EN AW-5754, минимальное r/t при 90 град [fetched] https://color-metal.ro/en/determining-minimum-bending-radius (значения EN 485-2):

| Состояние (temper) | 0.5-1.5 мм | 1.5-3 мм | 3-6 мм | 6-12.5 мм |
|---|---|---|---|---|
| H111 | 0.5 | 1.0 | 1.0 | 2.0 |
| H22 | 1.0 | 1.5 | 1.5 | 2.5 |

  Другие: 5052-H32 примерно как мягкая сталь; 6061-T6 не менее 6*s [fetched, страница fabricator о минимальной полке]. Заметьте, что 6082 T651 на color-metal требует 3.5-6.0*s, то есть твёрдые состояния сильно отличаются от AlMg3.
- Толстые плиты (8-30 мм): любое значение минимального радиуса: не найдено.
- Свободная гибка (air bending): внутренний радиус = процент от раскрытия V по материалу: нержавеющая 304 20-22 %, 5052-H32 13-15 %, мягкая холоднокатаная сталь 15-17 % (16 % базовое) [fetched] https://www.thefabricator.com/thefabricator/article/bending/k-factors-y-factors-and-press-brake-bending-precision. Другая страница того же издателя даёт 20 / 15 / 12 / 12 % (304 / CR сталь / 5052-H32 / HR сталь) [fetched] https://www.thefabricator.com/thefabricator/article/bending/air-forming-and-v-die-selection. Источники расходятся на несколько пунктов; r = 0.16*V — разумное среднее для мягкой стали.
- Раскрытие V: от 6 до 12 x s, оптимум 8 x s [fetched, страница air-forming]; 5-8 x s, хрупкие 8-12 x s [fetched, страница min-flange]. Немецкий цех: V около 8*s, V >= 2.5*(r+s) для больших радиусов [fetched] https://kemmeredelstahl.de/blech-biegen-tabelle.html. Ширины матриц из PDF cad.de: s=1: V8; 1.5-2.5: V12; 3: V16; 4: V24; 5: V30; 6: V40; 8-10: V60; 12: V80 [fetched].

## 4. Толщины проката и стандарты

- EN 10131 (холоднокатаный без покрытия, малоуглеродистый): таблицы допусков от 0.35 до 3 мм в таблице ArcelorMittal [fetched] https://flateurope.arcelormittal.com/repository/fce/PDF-technical-chapters/Prcat_Toleranceandconversiontables.pdf. Thyssenkrupp поставляет холоднокатаный лист 0.40-4.00 мм по EN 10131 [fetched] https://www.thyssenkrupp-steel.com/media/content_1/publikationen/lieferprogramme/thyssenkrupp_lieferprogramm_steel.pdf.
- EN 10051 (горячекатаная полоса/лист, нарезанный из широкой полосы): допуски от 2 до 25 мм в той же таблице ArcelorMittal; thyssenkrupp без травления 1.50-25.40 мм, с травлением 1.20-12.50 мм [fetched].
- EN 10029 (горячекатаный толстый лист, plate): 3 мм <= t <= 400 мм, ширина >= 600 мм, классы толщины A-D [fetched] https://standards.iteh.ai/catalog/standards/cen/d2531cf9-1a0c-4a80-afa8-135043d46f7c/en-10029-2010.
- EN 485 (алюминий, части 2/3/4: свойства, допуски горячекатаного, допуски холоднокатаного): существование подтверждено только списками поиска [snippet] https://www.rightonblackburns.co.uk/products/metals/aluminium-alloys/en-standards-for-rolled-aluminium; диапазон толщин: не найден.
- Немецкий складской поставщик стали перечисляет горячекатаный лист/плиту S235JR толщин 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30 мм [fetched] https://www.bieber-marburg.de/wp-content/uploads/2025/12/lagervorratsliste.pdf. Значит, для стали список CADaster реалистичен от 2 мм; 1 мм существует как холоднокатаный (EN 10131). Складские толщины нержавеющей стали и алюминия: не найдены.
- Отсутствуют в списке: 0.5, 0.6, 0.8 (типичный лист в таблицах допусков и в таблице kemmer), 1.2, 1.25, 1.5, 2.5 [fetched, таблица kemmer перечисляет 0.8, 1.25, 1.5, 2.5]; также 3.5 и 18 мм часты в списках плит [memory]. Диапазон холоднокатаного заканчивается на 3-4 мм; плиты 35, 40, 50 мм существуют по EN 10029 до 400 мм.

## 5. Как это хранят другие САПР

- **Таблица калибров SolidWorks (gauge table)** (файлы Excel, по одному на материал, папка задаётся в File Locations): гибридные таблицы с толщиной, радиусом гиба, K-фактором, вычетом на гиб, припуском на гиб; если K есть, используется K, иначе BD/BA [fetched] https://sendcutsend.com/blog/how-to-import-and-use-sheet-metal-gauge-tables-in-solidworks/, https://mechanical-engineering.com/solidworks-bend-table-sheet-metal-gauge/ (простая таблица: толщина стенки, радиус инструмента, K-фактор). Официальные страницы справки вернули только оболочки навигации, точные заголовки столбцов: не найдены.
- **FreeCAD SheetMetal**: либо объект Spreadsheet со столбцами «Radius / Thickness» и «K-factor (ANSI|DIN)», либо внешний CSV в каталоге библиотеки (пример выше: Thickness,KFactor) [fetched] https://github.com/shaise/FreeCAD_SheetMetal. Формулы в таблицах допускаются с версии 0.7.57.
- **Creo Elements/Direct Sheet Metal**: таблицы цеха задаются в файле цеха на Lisp через sha-define-shop-table (TABLE-TITLE, COLUMNS, UNITS, CONTENTS, KEY); столбцы bend_form_allow: материал, толщина, угол, радиус, припуск; плюс таблицы отгиба кромки (hem) и смещения (offset); столбец K_FACTOR в таблице материалов читается формулой с фиксированным K; поддерживаются и ANSI, и DIN k [fetched, страница PTC о припусках]. Таблицы гибов Creo Parametric: блок формул, данные таблицы (радиус, толщина, припуск для 90 град, интерполируется, масштабируется по angle/90), список материалов, уравнение преобразования [fetched, страница PTC о таблицах гибов].
- Таблица гибов **Inventor**: строки = угол, столбцы = радиус, ячейка = вычет на гиб, интерполируется, одна таблица на толщину, ASCII .txt [fetched] https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-47E4DD07-AD62-4673-806F-09DECD229B65.htm.
- Поля правила **Fusion**: имя, описание, единицы, метка материала, толщина, минимальный зазор, радиус гиба, тип развёртки (Linear) + K-фактор, разгрузка гиба (форма Round/Straight/Tear, остаток, ширина, глубина), разгрузка угла из 2 гибов (форма, размер, расположение), разгрузка угла из 3 гибов [fetched] https://help.autodesk.com/cloudhelp/ENU/Fusion-Sheet-Metal/files/SM-RULES-REF.htm. Значения по умолчанию: не найдены.

## 6. Разгрузка (relief) и минимальная полка

- Минимальная полка (листогиб, свободная гибка): около 3 x s [fetched, страница fabricator о минимальной полке]; 4 x s [fetched] https://www.thefabricator.com/article/bending/design-tips-for-sheet-metal-bend-relief-small-holes-hole-distortion-near-bends-and-minimum-flange-widths; около 0.7 x V (снаружи) [fetched, kemmer]; значения kemmer: s=1: 6, 2: 11, 3: 17 мм. Минимумы Z-профиля из PDF cad.de: s=1: 7, 2: 8, 3: 11, 4: 16, 5: 20, 6: 25, 8-10: 38, 12: 50 мм [fetched, столбцы перепутаны]. Источники расходятся примерно в 3-6 x s; использовать 0.7*V по умолчанию.
- Разгрузка: ширина = s + r по странице fabricator с советами по проектированию [fetched, URL выше]; ширина >= s/2 и глубина >= s + r + 0.5 мм по SendCutSend [fetched] https://sendcutsend.com/blog/guide-to-designing-bend-reliefs; TU Dresden: ширина >= 1 мм [fetched] https://tu-dresden.de/ing/elektrotechnik/die-fakultaet/fakultaetswerkstatt/werkstattteil-praezisionsmechanik/hinweise-fuer-biegeteile. Они расходятся; правило глубины (s + r + небольшой запас) — согласованное.
- Отверстия: край не менее 2 x s от начала гиба [fetched, советы fabricator]; Protolabs говорит 4 x s от краёв и линий гиба [fetched, URL Protolabs выше].

## Что должен сделать CADaster

Один файл библиотеки на материал, одна строка на толщину (TOML или CSV, единицы мм, строка комментария с источником):

`thickness_mm, material, inner_radius_mm, k_factor, v_die_mm, min_flange_mm, relief_width_mm, relief_depth_mm, method`

Также хранить `k_convention = "ANSI"` (нейтральная ось K*s) и никогда не смешивать с DIN k. Строки — это значения по умолчанию; допускаются переопределения для отдельной детали и необязательная кривая r/s -> K на материал для интерполяции (как во FreeCAD).

Предлагаемые значения по умолчанию и уверенность:
- inner_radius = 1*s для стали и AlMg3 до 6 мм (medium: fabricator, MB 822, color-metal согласуются); 2*s для s >= 8 (low: не найдено, собственное предложение); нержавеющая 1*s (medium).
- k_factor: формула DIN K = (0.65 + 0.5*lg(r/s))/2, то есть 0.325 при r = s (high для формулы, medium для физической истины; реальный K зависит от оснастки, поэтому допустить измеренное переопределение). Альтернатива — фиксированный 0.40 по образцу стальной таблицы FreeCAD (medium-low).
- v_die = округлить вверх до стандартных ширин матриц выше (8*s как формула; medium-high).
- min_flange = 0.7*v_die (medium).
- relief_width = max(s, 1 мм), relief_depth = s + r + 0.5 мм (medium-low; источники расходятся).
- method = air (допущения по K выше — для air; bottoming повышает K примерно на 0.04-0.09 для малых радиусов по таблице).
- Список толщин: оставить 13 перечисленных плюс 0.5, 0.8, 1.2, 1.5, 2.5, 3.5. Строки для s > 12 мм допускают гибку только с предупреждением (нет проверенных данных).

Not verified (не проверено): оригинальный текст DIN 6935, минимальные радиусы для S235/DC01 и толстых плит, диапазон толщин EN 485, заголовки столбцов SolidWorks, значения Fusion по умолчанию, измеренный K для каждого материала.

## Supervisor check (2026-12-20) (проверка руководителем)

Перепроверено повторным открытием источников:
- FreeCAD `mild_steel.csv`: совпадает с отчётом строка в строку (K 0.40 до 6 мм, 0.35 при 8 и 10, 0.30 при 15).
- Пример DIN: pi/2 * (2 + 0.65) - 8 = -3.837, пересчитано, верно.
- de.wikipedia «Biegeverkuerzung»: две формулы заданы по углу РАСКРЫТИЯ beta (одна для 15 до 90 градусов, одна для 90 до 165, пренебрежимо мало выше 165), а шкалы — DIN 0..2 против ANSI 0..1, что подтверждает K = k/2.

Поправка: раздел 1 обозначает две формулы DIN как «alpha <= 90» и «alpha > 90». Диапазоны относятся к углу раскрытия beta; при alpha = 180 - beta член с tan относится к углам гиба МЕНЬШЕ 90 градусов (beta больше 90), а не больше. Обе формы согласуются при 90 градусах. (Сам текст формулы на странице не был виден; отнесение сделано по названиям углов там и по моему знанию стандарта, поэтому: вероятно, не доказано.)

Что важно для CADaster:
- HIGH (высокая важность). K — именно ANSI (нейтральное волокно на K * s от внутренней стороны), K = k/2, k = 0.65 + 0.5 * lg(r/s), 1 выше r/s = 5. Библиотека задаёт K на строку; пустой K вычисляется по этой формуле.
- HIGH. CADaster вообще не нужны компенсационные значения: длина развёртки — это сумма прямых участков плюс alpha * (r + K * s) для каждого гиба, взятая из геометрии. Поэтому вопрос, какой диапазон углов использует какую формулу DIN, не может изменить наш результат; v — лишь число для показа в целях сравнения.
- HIGH. Формат строки и список толщин (13 заданных плюс 0.5, 0.8, 1.2, 1.5, 2.5).
- MEDIUM. V-матрица, наименьшая полка, разгрузка: столбцы в библиотеке, используются позже для предупреждений.
- NOT USABLE (непригодно). «r = 0 для аустенитной стали до 3 мм» (MB 822): подозрительно, не используется. Значений для плиты свыше 12 мм: не найдено, такие строки помечаются как not verified.
