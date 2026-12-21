Русская копия файла research-direct-cad.md. Основная версия — английская.

# Прямые (без истории построения) механические САПР: практика интерфейса

Примечание о границах: официальные страницы справки читались там, где были доступны. Многие страницы оказались лишь отчасти информативными, поэтому много ячеек ниже содержат «not verified» (не проверено). Собственный сайт справки KeyCreator вернул ошибку, поэтому он опирается на один обзор 2009 года.

## 1. Рабочие плоскости (workplanes)

| Программа | Создание на грани / со смещением / под углом | Отображение и сетка |
|---|---|---|
| Creo Elements/Direct | Рабочая плоскость может лежать на грани детали или параллельно активной рабочей плоскости, в любой 3D-ориентации (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html). Диалог положения: параллельно грани, параллельно рабочей плоскости, две точки, точка+направление, три точки, начало мировой системы координат, плюс относительная длина и относительный угол поворота (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html). | Прозрачная бесконечная плоскость, нарисованная с рамкой, которая растёт, чтобы вместить лежащие на ней профили (https://support.ptc.com/help/creo/ced_modeling/r20.5.0.0/en/ced_modeling/OSDM_Main/Workplanes_Overview.html). Переключатель сетки: not verified. |
| Plasticity | Выбрать грань или область и нажать Space; грань+ребро даёт перпендикулярную плоскость; две противоположные грани дают срединную плоскость; три точки дают плоскость; Ctrl+Space использует текущий вид (https://doc.plasticity.xyz/plasticity-essentials/construction-plane). Смещение/угол: not verified. | Вид поворачивается к новой плоскости; временную плоскость можно сохранить и переименовать в outliner (дереве объектов) (та же страница). Переключатель привязки к сетке справа вверху (https://doc.plasticity.xyz/plasticity-essentials/grid-and-snap). |
| Shapr3D | Выбрать плоскость или грань перед эскизом (https://support.shapr3d.com/hc/en-us/articles/18816009328284-Sketching-in-Shapr3D). | Сетка переходит на плоскость эскиза, вид поворачивается перпендикулярно ей; сетка всегда включена, выбрать можно только её базовую плоскость; фиксатор сохраняет размер клеток при масштабировании (https://support.shapr3d.com/hc/en-us/articles/13079113458332). |
| Fusion (прямой режим) | Плоскости со смещением/углом: not verified. Прямой режим просто выключает timeline (временную шкалу истории) (https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-DO-NOT-CAPTURE-DESIGN-HISTORY.htm). | not verified |
| SpaceClaim/Discovery, Solid Edge ST, NX sync, IronCAD, KeyCreator | not verified | not verified |

Общая практика: плоскость из выбранной грани (одно действие), сохранённая именованная плоскость и камера, поворачивающаяся перпендикулярно плоскости при начале эскиза. Creo и Shapr3D показывают, что видимый размер плоскости — лишь рамка отображения.

## 2. Помощь при эскизе и привязки

- Solid Edge: удержание Alt останавливает IntelliSketch в поиске связей; отпускание возвращает их (https://blogs.sw.siemens.com/solidedge/alternate-reality-51-uses-of-the-alt-key-in-solid-edge/).
- Plasticity: у привязки к сетке есть переключатель; Ctrl, удержанный во время перетаскивания, отключает её для этого перетаскивания; Ctrl+X временно отключает привязки к объектам и перебирает типы привязок (https://doc.plasticity.xyz/plasticity-essentials/grid-and-snap).
- Shapr3D: значок привязки к сетке; фиолетовые направляющие линии и всплывающие подсказки для концов и середин; эскизы могут служить вспомогательной геометрией; есть ограничения вроде совпадения (coincident) (https://support.shapr3d.com/hc/en-us/articles/13079113458332, https://support.shapr3d.com/hc/en-us/articles/18816009328284-Sketching-in-Shapr3D).
- Creo Elements/Direct: есть «Catch mode» (режим захвата), определяющий, к чему привязывается щелчок (https://support.ptc.com/help/creo/ced_modeling/r20.7.0.0/en/ced_modeling/OSDM_Main/General_ProjectGeoCoord.html). Вспомогательные линии и клавиша подавления: not verified.
- SpaceClaim, Fusion, NX, IronCAD, KeyCreator: вспомогательные линии параллельности/перпендикулярности/угла и клавиша подавления not verified.

## 3. Выбор: активное и выбранное

| Программа | Что найдено |
|---|---|
| SpaceClaim | Инструмент Select имеет режимы рамки (слева направо = полностью внутри, справа налево = касание), лассо, многоугольника, кисти (paint), границы (boundary); наведение заранее подсвечивает то, что было бы выбрано; фильтр выбора ограничивает типы (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/select/r_selecting_modes.html). Двойной/тройной щелчок: not verified. |
| Solid Edge ST | «Live Rules» (живые правила): выбор грани выбирает также грани, связанные действующими правилами (концентричность, параллельность, касание); правила показаны зелёным/красным/оранжевым в панели (https://blogs.sw.siemens.com/solidedge/synchronous-technology-and-live-rules/). |
| NX sync | Опция «Find Clone» выбирает все подходящие отверстия (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/). |
| Creo Elements/Direct | Двойной щелчок по элементу браузера выбирает его; щелчок средней кнопкой показывает его предварительно в окне просмотра; строка состояния показывает текущую рабочую плоскость и деталь (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/UI_Overview.html). |
| IronCAD | Выбор деталей в браузере сцены может вызывать ручки TriBall или IntelliShape; активная сборка показана синим (https://www.ironcad.com/blog/whats-new-in-2025/). |
| Fusion, Shapr3D, Plasticity, KeyCreator | not verified |

Замеченная закономерность: существуют отдельные индикаторы для «активного» (строка состояния в Creo, синяя подсветка в IronCAD) и для «выбранного» (подсветка в окне просмотра, выбор в дереве). Точные цвета not verified.

## 4. Pull / move / push-pull (тянуть / переместить / вдавить-вытянуть)

- SpaceClaim: выбрать грань и тянуть; направление по умолчанию угадывается, а направляющая Direction исправляет его; добавление рёбер к выбору превращает вытягивание в выдавливание; вытягивание вокруг ребра поворачивает грань; существующие связи смещения, зеркала, массива сохраняются (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/pulling.html).
- Solid Edge ST: «steering wheel» (штурвал) привязывается к геометрии. Его ручка оси двигает вдоль направления, ручка плоскости свободно тянет в плоскости, кольцо вращает (https://blogs.sw.siemens.com/news/using-the-solid-edge-st-steering-wheel/).
- NX sync: Move Face — перетаскиванием стрелок или вводом значений; также Resize Hole, Replace Face, Delete Face, Resize Pattern, Radiate Face (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/).
- Creo Elements/Direct: «3D CoPilot» в окне просмотра позиционирует рабочие плоскости (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Position.html); перемещения граней not verified.
- KeyCreator 8.5 (2009): правка граней через ручки-стрелки размеров и диалоги; динамического push-pull тогда не было (https://www.digitalengineering247.com/article/kuboteks-keycreator-8-5-the-other-direct-modeler/cad). Текущее состояние not verified.
- IronCAD: параметрические IntelliShapes с ручками, принимающими вводимые значения (https://www.ironcad.com/blog/whats-new-in-2025/).
- Fusion, Shapr3D, Plasticity: not verified.

## 5. Браузер структуры (дерево)

- Creo Elements/Direct: браузер (F12) перечисляет детали, сборки, рабочие плоскости и другие элементы, и им можно выбирать объекты для перемещений (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/UI_Overview.html). У рабочей плоскости есть «owner» (владелец), выбираемый при создании (https://support.ptc.com/help/creo/ced_modeling/r20.4.0.0/en/ced_modeling/OSDM_Main/Workplanes_Create.html).
- SpaceClaim: дерево упорядочено плоско по созданию или импорту; перетаскивание перемещает; пункт контекстного меню «Move to New Component» создаёт компонент в активном компоненте; флажок скрывает объект и делает его значок серым; «Always Visible» в контекстном меню; есть переименование и блокировка; плоскости аннотаций нельзя переместить во вложенный компонент после добавления размеров (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/intro/t_intro_ui-tree_move.html, https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/intro/t_intro_ui-tree_visibility.html, https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/structure_tree.html).
- Прямой режим Fusion: браузер сохраняет старые элементы; правый щелчок — править, растворить (dissolve) или удалить (https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-DO-NOT-CAPTURE-DESIGN-HISTORY.htm).
- Plasticity: outliner; плоскости переименовываются двойным щелчком (https://doc.plasticity.xyz/plasticity-essentials/construction-plane).
- Типы узлов «face part» и «container»: not verified ни в одной программе.

## 6. Навигация мышью по умолчанию

| Программа | Вращение | Панорама | Масштаб | Показать всё (Fit) | Масштаб к курсору |
|---|---|---|---|---|---|
| Creo Elements/Direct | перетаскивание средней | правая, или Shift+средняя | колесо; Ctrl+средняя | not verified | not verified |
| Solid Edge | перетаскивание средней | Shift+средняя | колесо; Ctrl+перетаскивание масштабирует вокруг точки начала | двойной щелчок колеса | да через Ctrl+перетаскивание (колесо: not verified) |
| Fusion | Shift+средняя | средняя | колесо | двойной щелчок колеса | not verified |
| Shapr3D (мышь) | правая | средняя | колесо | not verified | not verified |
| SpaceClaim, NX, IronCAD, KeyCreator, Plasticity | not verified | | | | |

Источники: Creo (https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Main/Viewports_MoveObjects.html и обзор интерфейса выше), Solid Edge (https://blogs.sw.siemens.com/solidedge/25-uses-of-the-scroll-wheel-in-solid-edge/), Fusion (https://www.autodesk.com/products/fusion-360/blog/quick-tip-pan-zoom-orbit-preferences/), Shapr3D (https://support.shapr3d.com/hc/en-us/articles/13079128172956). У Creo есть альтернативный режим «CoCreate» с удержанием Ctrl (та же страница Creo). Fusion предлагает пресеты (SolidWorks, Inventor, Tinkercad, Alias, PowerMill); у Shapr3D тоже есть пресеты навигации (те же страницы Fusion и Shapr3D). Панель навигации Fusion предлагает Orbit (свободный или ограниченный), Pan, Zoom, Fit, Zoom Window, Look At (https://help.autodesk.com/cloudhelp/ENU/Fusion-GetStarted/files/GS-NAVIGATION-BAR.htm). У SpaceClaim тоже есть жесты перетаскивания правой кнопкой (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/Discovery/user_manual/mouse_gestures.html).

## 7. Организация ленты (ribbon)

- NX: есть группа «Synchronous Modeling» с выпадающим списком «More» (https://blogs.sw.siemens.com/designcenter/designcenternx-synchronous-modeling/).
- IronCAD: команды находятся на страницах ленты, таких как Sheet Metal (https://www.ironcad.com/blog/whats-new-in-2025/).
- SpaceClaim: справка организована вокруг панелей Select, Pull, Move, Fill и Structure (https://ansyshelp.ansys.com/public/views/secured/corp/v252/en/spaceclaim/index.html). Названия вкладок и групп: not verified.
- Creo Elements/Direct, Solid Edge, Fusion, KeyCreator, Shapr3D, Plasticity: not verified. Вместо вкладок Plasticity перечисляет палитру команд, P-меню, режим выбора и виджеты вида (https://doc.plasticity.xyz/plasticity-essentials/user-interface-overview).

## Что похоже на фактический стандарт

1. Колесо масштабирует; одна кнопка при перетаскивании вращает, одна — двигает панорамой; модификаторы Shift/Ctrl меняют роли (Creo, Solid Edge, Fusion).
2. Двойной щелчок колеса = показать всё (Solid Edge, Fusion).
3. Плоскость создаётся выбором грани одним действием; она получает имя и хранится в дереве (Plasticity, Creo).
4. Начало эскиза поворачивает камеру перпендикулярно его плоскости (Shapr3D, Plasticity).
5. Плоскость показана рамкой с границей, размер которой подогнан под содержимое, а не настоящим пределом (Creo).
6. Привязка к сетке — переключатель; удержание клавиши (Alt или Ctrl) ненадолго приостанавливает привязку (Solid Edge, Plasticity).
7. Наведение заранее подсвечивает; фильтр ограничивает выбираемые типы (SpaceClaim).
8. Pull: выбрать грань, тянуть вдоль угаданного направления, исправить направляющей или введённым значением (SpaceClaim, NX).
9. Дерево содержит сборки, детали, рабочие плоскости; видимость флажком; перетаскивание для перемещения; правое контекстное меню (Creo, SpaceClaim).
10. Активный компонент отмечается отдельно от выбора (IronCAD, Creo).
