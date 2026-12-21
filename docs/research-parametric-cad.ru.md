Русская копия файла research-parametric-cad.md. Основная версия — английская.

# Практика параметрических САПР: эскизы и структура детали/сборки

Метод: официальные страницы справки получены 2026-12-20. Если страница была недоступна (веб-справка SolidWorks вернула только навигацию; вики FreeCAD блокировала ботов, поэтому использовано зеркало) или молчала по какому-то пункту, пункт помечен «not verified» (не проверено). Пункты с пометкой «(memory)» — общие знания, которые это исследование не подтвердило.

## 1. Начало эскиза и выход из него
- Onshape: нажать Sketch, затем выбрать плоскость, грань детали или mate connector (точку сопряжения); зелёная галочка принимает, красный X отменяет, а ссылка Restore отменяет отмену (https://cad.onshape.com/help/Content/Sketch/sketch_basics.htm). Автоматический «look at normal» (поворот вида по нормали): not verified.
- SolveSpace: эскиз живёт в рабочей плоскости (workplane: точка плюс нормаль). Sketch > In Workplane выравнивает вид по ней и заставляет новые объекты лежать в ней; Sketch > Anywhere in 3d выходит из неё. W заново выравнивает вид (https://solvespace.readthedocs.io/en/latest/navigation.html, https://solvespace.com/ref.pl).
- FreeCAD: Attach Sketch привязывает эскиз к грани или плоскости; Leave Sketch сохраняет, Cancel Editing отбрасывает, выйти можно и по Esc (настройка). Toggle Section View скрывает всё перед плоскостью эскиза, чтобы модель оставалась видна (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html).
- SolidWorks, Inventor, Fusion, Creo, NX, Solid Edge: выбор плоскости или плоской грани, автоматический вид по нормали и полупрозрачная модель во время эскиза: not verified (memory: все делают примерно так, а выход — угол подтверждения или кнопка Finish Sketch).

Общая практика: сначала выбрать плоскость или плоскую грань, вид поворачивается по нормали, выход с явным принятием/отменой.

## 2. Вспомогательная и осевая геометрия
| Программа | Практика | Источник |
|---|---|---|
| SolveSpace | Toggle Construction; показана зелёным, не экспортируется; клавиша g во время эскиза | https://solvespace.com/ref.pl |
| FreeCAD | Toggle Construction Geometry (режим или преобразование); синяя; скрыта вне режима правки | https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html |
| Fusion | Опорные рёбра преобразуются во вспомогательные (Construction); используются для осей симметрии, интервалов | https://www.autodesk.com/products/fusion-360/blog/sketching-basics-in-autodesk-fusion/ |
| Creo | Вспомогательная осевая линия (construction centerline) пригодна только внутри эскиза; осевая линия-базис (datum centerline) становится осью (ось вращения); переключается мини-панелью Solid/Construction | https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html |
| Onshape | Инструмент Construction есть; подробности переключения not verified | https://cad.onshape.com/help/Content/Sketch/sketch_basics.htm |
| SolidWorks, Inventor, NX, Solid Edge | not verified |  |

Бесконечные вспомогательные линии: not verified ни в одной программе (memory: SolidWorks и Fusion их предлагают).

## 3. Ограничения (constraints) и подсказки привязок (inference)
Обычный набор: Onshape перечисляет Coincident, Concentric, Parallel, Tangent, Horizontal, Vertical, Perpendicular, Equal, Midpoint, Symmetric, Fix и другие (https://cad.onshape.com/help/Content/constraints.htm). Fusion добавляет Collinear и Curvature (https://www.autodesk.com/products/fusion-360/blog/mastering-sketch-constraints-autodesk-fusion-tutorial/). SolidWorks называет Horizontal, Colinear, Coradial, Perpendicular, Parallel, Tangent, Vertical, Concentric, Midpoint, Coincident, Equal, Symmetric (https://pressbooks.pub/solidworks1/?p=63). В SolveSpace есть точка-на-объекте, вертикаль, равная длина, симметрия и другие (https://solvespace.com/constraints.pl).

Автоопределение связей при рисовании (inference):
- Inventor: удержание Ctrl отключает inference для одного объекта; общий переключатель на вкладке Sketch (https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-1E504789-DFC6-4B59-81AA-1EFC1B656FB1.htm).
- FreeCAD: автоограничения включены по умолчанию, переключаются для каждого эскиза, клавиши подавления нет (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Sketcher_Workbench.html).
- NX: найденные связи появляются при рисовании; полезные вы превращаете в постоянные ограничения; создание можно отключить на уровне по умолчанию, сеанса или эскиза (https://blogs.sw.siemens.com/designcenter/how-to-control-sketch-behavior/).
- Fusion: есть горизонталь/вертикаль и подсказки по наведению; клавиша подавления not verified (тот же источник по Fusion выше).
- Onshape: индикаторы появляются рядом с курсором; клавиша подавления not verified (https://cad.onshape.com/help/Content/constraints.htm).
- SolidWorks (обычно называют Ctrl), Creo, Solid Edge: not verified.

Показ и удаление: Onshape показывает ограничения при наведении, Shift удерживает их видимыми, а удаление — щелчок по значку, затем Delete, или Constraint manager (https://cad.onshape.com/help/Content/constraints.htm). Fusion удаляет так же, щелчок по значку, затем Delete (страница ограничений Fusion выше). SolveSpace: not verified.

## 4. Размеры и степени свободы (DOF)
- В Onshape один инструмент Dimension (клавиша d), тип размера следует за тем, что выбрано. Размеры по умолчанию управляющие (driving); при переопределении новый становится управляемым (driven: серый, не редактируется) (https://cad.onshape.com/help/Content/Sketch/dimension.htm).
- SolveSpace: любой размер можно переключить в справочный (reference), который только сообщает значение (https://solvespace.com/constraints.pl). FreeCAD: справочные ограничения показаны в скобках (страница FreeCAD выше).
- Creo: размеры создаются автоматически как «weak» (слабые), становятся «strong» (сильными) после правки, а слабые могут исчезнуть; конфликты можно превратить в справочные размеры (https://support.ptc.com/help/creo/creo_sim/usascii/sim/simulate/sketcher/About_Dimensioning.html).
- Цвета: Onshape синий = недоопределён, чёрный = полностью определён, красный = ошибка (https://cad.onshape.com/help/Content/constraints.htm). Fusion чёрный = полностью определён, синий можно перетаскивать (https://www.autodesk.com/products/fusion-360/blog/sketching-basics-in-autodesk-fusion/). SolveSpace показывает оставшиеся DOF числом в Property Browser (https://solvespace.com/constraints.pl). FreeCAD, SolidWorks, Inventor, NX, Solid Edge: not verified.
- Ввод значения во время рисования: not verified ни в одной программе (Onshape лишь упоминает, что некоторые инструменты это допускают).

## 5. Сетка и привязка
SolveSpace: сетка выключена, пока не выбрано View > Show Snap Grid; точки привязываются к сетке только по запросу через Edit > Snap to Grid (https://solvespace.com/ref.pl). FreeCAD: настройки сетки и привязки находятся в диалоге Sketcher (страница FreeCAD выше). Остальные: not verified.

## 6. Элементы из эскиза
Группы выдавливания (extrude) в SolveSpace объединяются как union (объединение), difference (разность) или intersection (пересечение) (https://solvespace.com/ref.pl). Варианты new body / join / cut / intersect в других программах, направления, режимы глубины и ручки: not verified (memory: все предлагают эти четыре операции).

## 7. Детали, тела, сборки
- Fusion: активация компонента отправляет новые эскизы и тела в него; временная шкала (timeline) показывает только его элементы; родительские и соседние компоненты становятся полупрозрачными (https://help.autodesk.com/cloudhelp/ENU/Fusion-Assemble/files/GUID-C652E02F-0070-4DA0-A3E7-02BA9541D5A1.htm). Страница не описывает отметку в браузере и не определяет «selected» (выбранный).
- Inventor: при редактировании на месте (edit-in-place) активная деталь затенена, остальные прозрачны (https://help.autodesk.com/cloudhelp/2022/ENU/Inventor-Help/files/GUID-C79C36C9-A6DB-46C5-8864-41F66C750231.htm).
- SolveSpace: новая геометрия попадает в одну активную группу, выбираемую переключателем-радиокнопкой; прежние группы коричневые, более поздние скрыты; подключённые (linked) детали не редактируются и начинают с шестью степенями свободы (https://solvespace.com/ref.pl).
- Solid Edge: «ordered» — режим истории элементов, синхронный (synchronous) — другой; оба можно смешивать в одной детали (https://blogs.sw.siemens.com/solidedge/example-of-mixing-synchronous-and-ordered/).
- SolidWorks, Creo, Onshape, NX, FreeCAD: not verified.

## 8. Навигация мышью
| Программа | Вращение | Панорама | Масштаб | Показать всё (Fit) | Масштаб к курсору |
|---|---|---|---|---|---|
| Onshape | перетаскивание правой | Ctrl+правая или средняя | колесо | меню View-cube | not verified (https://cad.onshape.com/help/Content/View/view_navigation_and_the_view_cube.htm) |
| SolveSpace | средняя, или Shift+правая | правая, или Shift+средняя | колесо, +/- | View > Zoom to Fit | not verified (https://solvespace.readthedocs.io/en/latest/navigation.html) |
| FreeCAD, стиль «CAD» (по умолчанию) | средняя+левая или средняя+правая удержаны | средняя удержана, или Ctrl+правая | колесо | not verified | not verified; щелчок средней перецентрирует на указателе (https://reqrefusion.github.io/FreeCAD-Documentation-html/wiki/Mouse_navigation.html) |
| FreeCAD, стиль «SolidWorks» | перетаскивание средней | Ctrl+средняя | колесо, Shift+средняя | not verified | not verified (то же) |
| FreeCAD, стиль «Siemens NX» | перетаскивание средней | Shift+средняя | колесо, средняя+левая | not verified | not verified (то же) |
| SolidWorks, Inventor, Fusion, Creo, NX, Solid Edge | напрямую not verified; стили эмуляции FreeCAD намекают на настройки SolidWorks и NX по умолчанию | | | | |

## 9. Настройки
SolveSpace хранит пользовательскую конфигурацию в реестре Windows, иначе в файле .json; точный путь not verified (https://solvespace.com/ref.pl). У NX три уровня: настройки заказчика, сеанса, отдельного эскиза (https://blogs.sw.siemens.com/designcenter/how-to-control-sketch-behavior/). Цвета эскизов Creo задаются в его диалоге Options (https://support.ptc.com/help/creo/creo_pma/r13/usascii/part_modeling/sketcher/About_Points_and_Centerlines.html). Хранение горячих клавиш и мыши в остальных программах: not verified.

## Что похоже на фактический стандарт
1. Эскиз на плоскости или плоской грани; вид поворачивается по нормали; модель остаётся видимой, приглушённой.
2. Явное принятие/отмена для выхода из эскиза.
3. Вспомогательная геометрия — переключатель на каждом объекте с отдельным цветом, не экспортируется и не используется элементами.
4. Набор ограничений: coincident, horizontal, vertical, parallel, perpendicular, tangent, equal, midpoint, concentric, symmetric, fix.
5. Автоопределение связей при рисовании с символами у курсора; Ctrl подавляет его (проверено для Inventor).
6. Щёлкнуть по значку ограничения и нажать Delete, чтобы удалить его.
7. Один инструмент умного размера; по умолчанию управляющий, управляемый (серый), если иначе возникло бы переопределение.
8. Синий = недоопределён, чёрный = полностью определён, красный = конфликт.
9. Выдавливание предлагает new body / join / cut / intersect.
10. Один активный компонент или группа получает новую геометрию; остальные становятся полупрозрачными.
