Русская копия файла research-direct-ux-step.md. Основная версия — английская.

# Исследование: соглашения интерфейса прямых моделеров и обмен STEP

Метки: [fetched] = я открыл страницу и увидел утверждение; [snippet] = только выдержка из результатов поиска; [memory] = мои собственные знания, НЕ проверены. База справки PTC: `https://support.ptc.com/help/creo/ced_modeling/r20.x.0.0/en/ced_modeling/OSDM_Main/` (ниже сокращено PTC/; версия в URL как указано). Сегодня: 2026-12-20.

## Часть A. Соглашения пользовательского интерфейса

### A1. Creo Elements/Direct Modeling (CED)

**Рабочие плоскости (Workplanes)**
- Рабочая плоскость создаётся диалогом: имя, имя модели, владелец (owner); метод позиционирования выбирается на шаге, который ссылается на «Position a workplane». Приведены примеры: относительно детали или текущей WP, на грани, параллельно активной WP в центре детали. «Next» создаёт ещё одну WP поверх последней. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html
- Методы Position Wp: Dyn Pos (3D CoPilot), Par to Face (точка грани = начало WP 0,0), Par to WP, Two Points, Pt Dir, On Axis (выровнять ось U/V/W с гранью), Other (World Origin, Norm to WP, Pt Pt Pt, On Clipping Plane). Явного метода «offset» (смещение) нет; опция относительной длины Length сдвигает WP на расстояние. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html
- Наборы рабочих плоскостей и рабочие плоскости — узлы в браузере структуры, рядом со сборками, деталями, контейнерами, элементами. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/StructureBrowser_Overview.html

**Профили в 3D: «Pull», а не отдельные команды Extrude/Mill/Turn**
- В найденной справке команда называется **Pull** (Pull Linear, Pull Angular). Она превращает 2D-профиль в тело. Поле «Operation» содержит Automatic (по умолчанию), Add Material, Remove Material, так что одна команда покрывает выдавливание (добавление) и вырез/фрезеровку (удаление). [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Machining_Pull_Linear.html
- Типы вытягивания профиля: Distance, To Part, To Faces, To Point, To Plane. Направление: нормаль WP +w / -w / в обе стороны или заданное пользователем. Draft Angle (уклон) делает стороны конусными. [fetched] та же страница.
- Keep WP оставляет рабочую плоскость после вытягивания; Keep Prof оставляет профили; снять флажок — отбросить. Снятие Keep WP автоматически отключает Keep Prof. [fetched] та же страница и https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Machining_Example_Pull6.html
- «Pull Angular» существует (подобно токарной обработке); команда Punch/Stamp существует. Я видел только их заголовки. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/Machining_Pull_Angular.html , https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Machining_Punch_Stamp.html
- Названия «Extrude / Mill / Turn / Bore» как отдельные команды: **не найдены** в справке CED. Названия происходят из старой терминологии «machining» (страница модуля Creo Elements/Direct Machining существует: https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Modules/AdvMach_user.html [snippet]). Считать непроверенным.

**3D CoPilot (3D-манипулятор)**
- Появляется при щелчке по детали/грани/ребру во время Move, Pull и т. д. Бронзовые стрелки = направление перетаскивания, бронзовые кольца = вращение; перетаскивание показывает окно с текущим значением (со знаком или без, по настройке). Начало можно переместить (зелёный ромб, затем красное начало). [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/CoPilots_3DOverview.html
- Перетаскиваемые объекты привязываются к скрытой сетке и к граням, рёбрам, вершинам; удержание Shift приостанавливает привязку. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/CoPilots_3DFeatures.html
- Прямой ввод чисел: в поле «Length» диалога (или перетаскиванием); «Direction» можно перевернуть клавишей TAB; «Values» абсолютные или относительные. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Modify3D_Move.html

**Modify 3D (Move Face, Offset, Taper, Align) (изменение 3D: перемещение грани, смещение, уклон, выравнивание)**
- Перемещение грани: Modeling > Modify 3D > Move; выбрать Faces (Shift для нескольких); опции Keep Tan, Redo Blend, Extend, Alternative Solution; Preview, затем галочка. Грань нельзя переместить в её собственной плоскости. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Modify3D_Move.html
- Существуют страницы Pull грани / распознанного элемента, Taper (плюс advanced), Align faces, Stretch, Symmetrical move, Tangency. Подробности не читались. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Main/Modify3D_Taper.html , https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Modify3D_Align.html
- «Offset Face» как именованная команда: **не найдена** (Pull/Move с Distance это покрывает).

**Браузер структуры, share и copy (общий экземпляр и копия)**
- Логическое дерево сборок, деталей, элементов, рабочих плоскостей, наборов WP, контейнеров, наборов видов, систем координат, конфигураций. Флажок показывает/скрывает. Ctrl+щелчок или Shift+щелчок — множественный выбор. Перетаскивание перемещает детали/сборки внутри структуры. Имена по умолчанию a1, p1. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.2.0.0/en/ced_modeling/OSDM_Main/StructureBrowser_Overview.html
- Shared part («instance», общий экземпляр) = копия, сохраняющая связь с оригиналом; shared part нельзя изменить, она меняется, когда меняется оригинал. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Glossary.html
- У Share и Copy одинаковые параметры позиционирования (например, Start Multiple Positioning). Существует страница «selective instance». [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Main/Parts_13p5.html ; [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.6.0.0/en/ced_modeling/OSDM_Main/Parts_26.html

**Выбор (Selection)**
- Список выбора: Shift+левый щелчок начинает/возобновляет список и добавляет; XOR включён по умолчанию, поэтому щелчок по уже выбранному элементу его снимает; выбор рамкой перетаскиванием; средний щелчок завершает список; щелчок по пустому месту сбрасывает. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Select_Lists.html
- Таблица мыши (sdkey): Left = выбрать; Shift+Left начинает список, двойной щелчок удаляет; Middle = OK (на месте) / вращение (перетаскивание); Shift+Middle = список готов; Right = всплывающее меню (на месте) / панорама (перетаскивание); Ctrl+Right = динамический масштаб; Ctrl+Middle = динамическое вращение; Ctrl+Left = панорама. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/sdkey_mouse_tips.html (страница относится к классической раскладке клавиш; могут существовать другие раскладки: не проверялось)
- Режимы выбора / фильтры / «select focus»: страницы существуют (Select Mode, Select Tool); содержание не читалось. [snippet] https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Select_Mode.html

**Позиционирование деталей**
- Команда Position: Dyn Pos (инструменты на экране), Mate Align, Two Points, Dimension, Other (Line/Axis, Plane, Plane by 3 Points, Rotate, Normal, Radial, Free, Match 3 Points, Pt Dir Pt, Pt Dir Dir, By Ref CS); опции Direction, Length, Rot. Axis, Rot. Angle, абсолютные/относительные Values; Adv Assembly: Stop at Clash, Update Relations. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.1.1.0/en/ced_modeling/OSDM_Main/Parts_PositionPartAssembly.html

**Сечения / отсечение (clipping)**
- View > Clipping > New: General, On Face, On Axis. Один элемент отсечения содержит до шести плоскостей; плоскости жёстко связаны с моделью, их можно перетаскивать, включать для каждого окна просмотра и для каждой детали (Clipping Targets); линии отсечения появляются на срезанных гранях; элементы переключаются в браузере структуры; рабочую плоскость можно поставить On Clipping Plane. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/Rendering_ClippingPlanesWorking.html

**Проецирование геометрии на рабочую плоскость**
- Modeling > Draw > Project: Face, 3D Edge, 2D Edge, General (инструмент направления), Cross Sect, Outline. Каждый вариант существует как Construction geometry (вспомогательная) или Real geometry (реальная), и в диалоге можно переключаться между ними. [fetched] https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/3Dto2D.html

### A2. Solid Edge и SpaceClaim, кратко
- Solid Edge synchronous: «Live Rules» — это допущения (держать грани перпендикулярными базовым плоскостям, отверстие концентрично бобышке); каждое можно отключить; выбор одной грани может также выбрать концентричные грани; порядка родитель/потомок у правок нет. [fetched] https://blogs.sw.siemens.com/solidedge/synchronous-technology-and-live-rules/
- Steering wheel (штурвал): инструмент манипуляции; его можно перемещать за начало, Shift+подшипник вращает вокруг другой оси. Механика перемещения граней на странице не описана. [fetched] https://blogs.sw.siemens.com/solidedge/Steering-Wheel-The-Gateway-to-Synchronous-Modeling/
- Содержание справки SpaceClaim: Pull (смещение/выдавливание граней, скругление, фаска, вращение, протягивание, уклон); Move (ручка перемещения, массивы, Fulcrum — опорная точка); Fill (заполнение областей, удаление скруглений); Select в режимах рамки, лассо, многоугольника, кисти, границы; фильтрация выбора, «select similar». Combine: не найдено на прочитанной странице (страница обрезана). [fetched, частично] https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/spaceclaim/index.html
- Кнопки мыши по умолчанию у Solid Edge и SpaceClaim, поведение Combine в SpaceClaim: не найдено, только [memory].

**Общее у всех трёх?** Имеющиеся у меня свидетельства скудны; следующие общие идеи подтверждены страницами выше или моей памятью:
1. Грани толкаются/тянутся напрямую ручкой перетаскивания (CoPilot / steering wheel / ручка Pull+Move) и введёнными значениями. CED [fetched]; Solid Edge, SpaceClaim [fetched, только то, что эти инструменты существуют]. Подробности [memory].
2. Соседняя геометрия следует автоматически (CED: Keep Tan/Redo Blend; Solid Edge Live Rules; в SpaceClaim следуют скругления/переходы) [fetched для первых двух, memory для третьего].
3. Привязка к существующей геометрии при перетаскивании [fetched только для CED].
4. Множественный выбор с клавишей-модификатором и выбор рамкой [fetched для CED и режима рамки SpaceClaim; Solid Edge не проверялся].

### A3. Родные файлы CED
- .pkg: все данные проекта в одном файле; .bdl: одна или несколько деталей/сборок, при желании с чертежами (bundle, пакет, из Annotation); .sdp/.sda: файлы экземпляров детали/сборки; .sdpc/.sdac: файлы содержимого детали/сборки (Creo Parametric может их открыть); .ses: файл сеанса (открытые детали, рабочие плоскости, окружение), не переносим между версиями. [fetched] https://support.ptc.com/help/creo/creo_pma/usascii/data_exchange/interface/About_Opening_CoCreate_Part_Assy_Files.html ; https://support.ptc.com/help/creo/ced_modeling/r20.8.0.0/en/ced_modeling/OSDM_Main/Files_Types.html
- .mi = 2D-данные (профили, вспомогательная геометрия). [fetched] страница Files_Types выше.
- Внутренняя структура: **не найдена**; ничего не опубликовано. Разделение «экземпляр/содержимое» (.sda указывает на содержимое .sdac) видно только по названиям.
- Читатели: PTC Creo (Parametric/ATB) их открывает [fetched] https://support.ptc.com/help/creo/creo_pma/usascii/data_exchange/interface/To_Import_a_CED_Modeling_File.html [snippet]; Ansys перечисляет .pkg .bdl .ses .sda .sdp .sdac .sdpc как поддерживаемые форматы геометрического интерфейса [fetched] https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/ref_cad/cadCoCreate.html . CAD Exchanger, CoreTechnologie, Datakit, Okino: **не найдено** (страница Okino есть только для Pro/E [snippet] https://okino.com/proe.htm).

## Часть B. Обмен STEP

### B1. Сборки
- Механизм Part 21 (текстовый формат файла STEP): NAUO = одно вхождение компонента в его непосредственный родитель; CDSR связывает отношение структуры изделия с формой и различает несколько вхождений одного компонента; ITEM_DEFINED_TRANSFORMATION несёт размещение, где transform_item_1 в компоненте, transform_item_2 в сборке, порядок соответствует rep_1/rep_2. [fetched] https://steptools.com/stds/smrl/data/modules/item_definition_structure/sys/f_guide.htm
- Размещение через REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION с AXIS2_PLACEMENT_3D один сайт-разъяснение называет более совместимым (не авторитетный источник). Оговорки там: некоторым ядрам нужна транспонированная матрица, некоторые читают порядок наоборот, единицы нужно преобразовать. [fetched] https://takuto-na.github.io/step-standards-explained/comparison/assembly-support
- Документы CAx-IF/MBx-IF (опубликованы на https://www.mbx-if.org/home/?p=194 [fetched], только названия и версии):
  - STEP PDM Schema Usage Guide, Release 4.3 (янв. 2002, ProSTEP/PDES): охватывает BOM сборки, множественные вхождения, неявные/явные преобразования, разделение формы по нескольким файлам; сокращения NAUO/CDSR не были видны в прочитанной мной части. [fetched, частично] https://www.mbx-if.org/documents/pdmug_release4_3.pdf
  - External References v3.1 (2014): многофайловые сборки делаются через «Nested External References» (вложенные внешние ссылки), один файл на уровень; document_file + applied_document_reference на product_definition; пути относительно исходного файла; ссылка помечена как обязательная или информативная. Кодирование вложенных ссылок: обрезано, не читалось. [fetched, частично] https://mbx-if.org/home/wp-content/uploads/2024/05/rec_prac_ext_ref_v31.pdf
  - Product & Assembly Structure v4.0 (2025-10): это для AP242 **XML**, а не Part 21. Предлагает монолитный файл или один XML на узел сборки («nested»), и говорит, что включение предпочтительнее ссылки. [fetched, частично] https://www.mbx-if.org/documents/rec_prac_ap242xml_assy_struct_v3.1.pdf (v3.1; файл v4.0 я не открывал)
- Какой из них ожидает конкретная крупная система для Part 21 в одном файле: не найдено. [memory] говорит, что однофайловый NAUO/CDSR — универсальная основа.

### B2. Цвета, имена, проверка (validation)
- Цепочка цвета: STYLED_ITEM > PRESENTATION_STYLE_ASSIGNMENT > SURFACE_STYLE_USAGE > ... > цвет; рекомендуются обе стороны (.BOTH.). OVER_RIDING_STYLED_ITEM переопределяет грани/рёбра. Приоритет сверху вниз: узел сборки, деталь, тело, оболочка, грань/ребро. Нулевой стиль (null style) на уровне сборки сохраняет цвета компонентов. Цвет на экземпляр: CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM (значимы только цвет и видимость). [fetched] https://www.mbx-if.org/documents/rec_prac_styling_org_v19.pdf (название документа «Model Styling and Organization», на странице индекса текущая v1.10)
- Слои: PRESENTATION_LAYER_ASSIGNMENT с именем и элементами; без вложенности; одно назначение на слой; избегать пустых имён; при импорте объединять одинаковые имена; невидимость может ссылаться на слой. [fetched] тот же документ.
- Свойства проверки (validation properties): тела — объём, площадь поверхности, центр масс (MEASURE_REPRESENTATION_ITEM, CARTESIAN_POINT); поверхности — площадь+центр; кривые — длина+центр; наборы точек — количество+центр; габаритный параллелепипед (bounding box); точки выборки COPS; сборка: число дочерних элементов и «notional solids centroid» (условный центр тел). Документ «Geometric and Assembly Validation Properties», v4.6 по адресу https://www.mbx-if.org/documents/rec_prac_gvp_v46.pdf [fetched]. Документ требует, чтобы экспортёры прикрепляли их на уровне детали [fetched, тот же].
- Используют ли их распространённые читатели? Один сайт-разъяснение говорит, что получатель пересчитывает и сравнивает [fetched] https://takuto-na.github.io/step-standards-explained/implementation/validation-and-caxif ; какие системы действительно проверяют: **не найдено**.

### B3. Резьбы
- Форум Inventor: резьбы — «data-only, with cosmetic texture» (только данные, с косметической текстурой); для экспорта в STEP выбрать «Modelled» резьбы (или стороннего моделировщика). Единичная ветка форума, не стандарт. [fetched] https://forums.autodesk.com/t5/inventor-forum/exporting-threads-to-step/m-p/12752921
- В CAx-IF на странице индекса нет документа о резьбах. [fetched] https://www.mbx-if.org/home/?p=194 (в стандарте AP242 есть объекты резьбы [memory], не проверено).
- Основной профиль ISO 68-1 (вторичный источник): угол профиля 60°; вершина срезана на H/8, впадина на H/4; глубина около 0.614 P (страница даёт 0.614 x шаг; H = 0.866 P — [memory], страница потеряла формулу). [fetched] https://engineersedge.com/hardware/iso_681_metric_thread_14599.htm . Сам стандарт платный: предпросмотр https://webstore.ansi.org/preview-pages/ISO/preview_ISO+68-1-2023.pdf [snippet]. Выведенные значения (моя арифметика из H = 0.866025 P): глубина наружной резьбы 5/8 H = 0.5413 P; внутренней тоже 5/8 H; число 0.614 P — высота наружной резьбы с обычным скруглённым дном впадины (h3 = 0.6134 P) [memory].
- Советы по печати (НЕ стандарты, сообщество/производители): около 0.1-0.2 мм зазора на сторону при FDM, гайка по номиналу, болт меньше; ось резьбы перпендикулярна столу; наружные резьбы меньше M6 декоративные; шаг меньше примерно 0.5 мм непрактичен с соплом 0.4 мм; фаска 45 градусов на входах; трапецеидальная/ACME печатается лучше, чем 60-градусная V-образная, но при сопряжении с металлом использовать треугольный профиль. [fetched] https://all3dp.com/2/3d-printing-threads-and-screws-all-you-need-to-know/ . Snapmaker: уменьшить наружную резьбу малым отрицательным смещением, сначала испытать, высота слоя 0.12 до 0.16 мм, 3 до 4 периметров. [fetched] https://www.snapmaker.com/blog/3d-printing-threads

## Что должен сделать CADaster

### Соглашения интерфейса
1. Левый щелчок выбирает; Shift+щелчок начинает или расширяет список выбора; повторный щелчок по выбранному снимает его (XOR); щелчок по пустому месту сбрасывает; перетаскивание рамкой выбирает. Свидетельства: сильные для CED [fetched]. Метка: **только Creo Elements Direct** (выбор рамкой есть в SpaceClaim [fetched]; остальные не проверялись). Заметьте, что собственное пожелание владельца проекта (Shift для нового выбора; простой щелчок добавляет; без случайного сброса) отличается от CED, где простой щелчок заменяет: решить явно.
2. Средняя кнопка: на месте = OK/завершить, перетаскивание = вращение; правая: на месте = всплывающее меню, перетаскивание = панорама; Ctrl+правая = масштаб. **Только Creo Elements Direct** [fetched]. Раскладка других моделеров: not verified.
3. Профиль на рабочей плоскости, затем одна команда Pull с Add / Remove / Automatic и типами Distance / To Face / To Part / To Plane, угол уклона, флаги «keep WP / keep profile» (keep по умолчанию выключены; keep profile следует за keep WP). **Только Creo Elements Direct** [fetched]. Прямое выдавливание эскизов существует везде [memory].
4. Создание рабочей плоскости: параллельно грани, параллельно WP, две точки, точка+направление, по оси, три точки, на плоскости отсечения; относительная длина для смещения. **Только Creo Elements Direct** [fetched].
5. Ручка прямой манипуляции со стрелками и кольцами, текущее значение, введённое расстояние, Shift отключает привязку, Tab переворачивает направление. CED [fetched]; steering wheel / ручка Move есть в остальных [fetched, что они существуют]. Метка: **общее у всех трёх** (принцип), точные клавиши только CED.
6. Перемещение грани по умолчанию сохраняет соседние касания и переходы с переключателями. CED [fetched] / Solid Edge Live Rules [fetched]. Метка: **общее** (слабо подтверждено).
7. Проецировать 3D на активную WP как вспомогательную или реальную геометрию (грань, ребро, контур, сечение). **Только Creo Elements Direct** [fetched].
8. Браузер структуры с видимостью флажком, множественным выбором, перепривязкой родителя перетаскиванием; «share» = связанный экземпляр (только чтение, следует за оригиналом) против «copy» = независимая копия. **Только Creo Elements Direct** [fetched, но семантика правки share/copy за пределами глоссария не проверена].
9. Отсечение: до шести плоскостей, жёстко связанных с моделью, на элемент, по окну просмотра и по детали, линии отсечения; создание по грани/оси. **Только Creo Elements Direct** [fetched].
10. Позиционирование: динамическое, mate/align, две точки, точка-направление, относительные или абсолютные значения. **Только Creo Elements Direct** [fetched].

### Возможности STEP, самое важное сначала
1. Однофайловая сборка с цепочкой PRODUCT, NAUO + CDSR + ITEM_DEFINED_TRANSFORMATION, экземпляры одной детали делят одно определение. Поддержка: механизм [fetched] (steptools); что все основные системы это принимают [memory].
2. Твердотельная геометрия B-rep (многообразные тела, advanced faces). [memory], здесь не исследовалось.
3. Цвета на тело и на грань через STYLED_ITEM / OVER_RIDING_STYLED_ITEM, нулевой стиль на уровне сборки; переопределение на экземпляр — позже, по желанию. Поддержка: сильная [fetched] (документ по стилям).
4. Имена деталей и экземпляров (имя PRODUCT) и назначения слоёв с уникальными именами. Поддержка: слои [fetched]; имена изделий [memory].
5. Свойства проверки (объём, площадь, центр масс на деталь; число дочерних элементов на сборку) при экспорте; проверка при импорте, если они есть. Поддержка: определение [fetched]; реальное использование читателями не найдено, поэтому считать дешёвой необязательной возможностью.
6. Внешние ссылки (многофайловые вложенные сборки), относительные пути, сначала только чтение. Поддержка: концепция [fetched, частично]; кодирование не читалось.
7. Резьбы: экспортировать как косметические данные, только если пользователь их моделирует; для печати экспортировать смоделированную винтовую геометрию. Поддержка: одна ветка форума [fetched]; рекомендованной практики не найдено. Низкая уверенность.

## Supervisor check (2026-12-20) (проверка руководителем)

Перепроверено повторным открытием источника:
- steptools.com о сборках: подтверждено. Первый элемент ITEM_DEFINED_TRANSFORMATION лежит в представлении КОМПОНЕНТА, второй — в представлении сборки. Наш писатель сборок (crates/app/src/stepasm.rs) помещал оба в сборку; OpenCascade всё равно читал. Исправлено в тот же день, прочитано обратно через OpenCascade: те же положения.

Что важно для CADaster:
- HIGH (высокая важность). Один «Pull» с Add / Remove / Automatic, «to face / to part / to plane», keep workplane, keep profile: наша панель выдавливания — та же идея; не хватает «to face» и «сохранить эскиз».
- HIGH. Проецировать на рабочую плоскость как реальные или вспомогательные линии; плоскости отсечения по грани или оси: оба просил владелец проекта, оба стандартны в Creo Elements/Direct.
- РЕШЕНО ВОПРЕКИ ИСТОЧНИКУ. Выбор: в Creo Elements/Direct простой щелчок заменяет выбор, а щелчок по пустому месту очищает его. Владелец проекта попросил обратное (случайный щелчок ничего не меняет); его правило есть в программе.
- MEDIUM. Мышь: Creo Elements/Direct вращает средней кнопкой и двигает правой; у нас наоборот, и это живёт в настройках. Готовый набор настроек мыши «как в Creo Elements/Direct» дёшев.
- MEDIUM. Цвета в STEP (STYLED_ITEM), имена, свойства проверки (ядро уже знает объём и площадь).
- LOW. Внешние ссылки; резьбы (тонкие свидетельства; числа ISO 68-1 частично по памяти: проверить стандарт перед созданием инструмента резьбы).
- OPEN (открыто). .pkg / .bdl: ничего не опубликовано; ждём образцы файлов от владельца проекта.
