Русская копия файла research-sheet-weld-pdm.md. Основная версия — английская.

# Листовой металл, сварные конструкции, крепёж, чертежи и PDM: сложившаяся практика

Примечание о границах: многие страницы справки производителей (SolidWorks, Creo, Siemens) не загрузились в инструмент получения страниц, поэтому утверждения опираются на страницы, которые загрузились, и на списки результатов поиска. Всё остальное помечено «not verified» (не проверено). Источники указаны в скобках.

## 1. Листовой металл

Обычная практика: деталь — это базовая полка/язычок (base flange/tab) одной толщины, радиус гиба по умолчанию и правило расчёта гиба. Гибы и полки добавляются как элементы (features), а развёртка — производный вид той же модели, а не отдельный файл.

| Тема | Что делают программы |
|---|---|
| Расчёт гиба | SolidWorks предлагает четыре метода: K-фактор (положение нейтральной линии, от 0 до 1), фиксированный припуск на гиб (bend allowance), фиксированный вычет на гиб (bend deduction) и таблицы гибов, которые ищут значения по углу и толщине; автор советует K=0.5, если нет данных (https://blogs.solidworks.com/tech/2014/10/understanding-bend-allowance-options-in-solidworks.html). Onshape предлагает припуск, K-фактор и вычет, редактируемые для каждого гиба в его таблице листового металла (https://www.onshape.com/en/resource-center/tech-tips/mastering-sheet-metal-bend-calculations, https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). В Solid Edge тоже есть «bend tables», но статья описывает их как помощь в порядке изготовления на чертеже, то есть другой смысл (https://support.sw.siemens.com/en-US/okba/PL8520720/Using-Bend-Tables/index.html). Inventor, Creo, NX, FreeCAD: not verified. |
| Синхронизация развёртки | Onshape держит плоский вид связанным с таблицей и 3D-моделью; правки добавляют элемент joint-modify (https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). Другие программы: not verified, но все выводят её из согнутой модели. |
| Экспорт DXF | Inventor кладёт линии границ гиба и осевые линии гиба вверх/вниз на отдельные слои (IV_TANGENT, IV_BEND, IV_BEND_DOWN), слои можно отключить, а R12 типичен для станков (https://help.autodesk.com/cloudhelp/2014/ENU/Inventor/files/GUID-35CE5947-6387-47AB-933C-ED9C92CFB778.htm). SolidWorks использует пользовательское сопоставление слоёв с цветами и типами линий для гибов вверх и вниз (https://www.javelin-tech.com/blog/?p=40333); сервис резки советует стиль типа осевой линии, а не Hidden (https://sendcutsend.com/blog/how-to-map-bend-lines-into-layers-and-linetypes-in-solidworks/). Onshape позволяет показывать или скрывать осевые линии гибов, линии касания, контуры формовок и плоские эскизы (https://cad.onshape.com/help/Content/PartStudio/sheet_metal_table.htm). |
| Пометки гибов на чертежах | Пометки направления и угла: not verified. |

Различие: имена слоёв в Inventor фиксированы, а в SolidWorks свободно сопоставляются. Общего для производителей стандарта имён слоёв не найдено.

## 2. Сварные конструкции и сварные сборки

- SolidWorks рассматривает сварную конструкцию (weldment) как одну многотельную деталь, построенную по эскизам, с силовыми элементами (structural members) из библиотеки профилей, плюс косынки, торцевые заглушки и подрезка (https://3dswym.3dexperience.3ds.com/wiki/solidworks-news-info/working-with-weldments-solidpractices_hrBTtWa2QNaDQPwQVtljAw).
- Сварные швы: твёрдотельные угловые швы тяжёлые; косметические (cosmetic) легче и рекомендуются, где возможно (тот же источник).
- Механическая обработка после сварки: производная конфигурация «As Machined» сохраняет элементы обработки, а «As Welded» их подавляет; перечень вырезки (cut list) на чертеже следует «As Welded» (тот же источник).
- Cut list (перечень заготовок): одинаковые тела группируются автоматически, служат производственной спецификацией (BOM) и несут такие свойства, как длина, угол и материал (тот же источник).
- Альтернатива, сварная сборка из отдельных деталей с вырезами на уровне сборки, существует в Inventor (среда Weldment) и Creo; not verified.
- Обозначения сварки по ISO 2553 в каждой программе: not verified.
- Уровни «изготовлено у себя / покупное» в спецификации: not verified для каждой программы; обычно это свойство позиции в PDM.

## 3. Крепёж и отверстия

- SolidWorks: содержимое Toolbox, Hole Wizard (мастер отверстий) и Smart Fasteners, которые вставляют подходящие болты в отверстия (https://help.solidworks.com/2022/English/SolidWorks/toolbox/HIDD_TOOLBOX_SMART_FASTENERS.htm; тело страницы не загрузилось, виден только заголовок). Подробности сквозных отверстий через пакет деталей (stack-through holes): not verified.
- Аналоги: Inventor Content Center, библиотеки Creo и Solid Edge, верстак Fasteners в FreeCAD; not verified.
- Размеры отверстий под зазор берутся из ISO 273, где приведены диаметры отверстий для резьб от 1 до 150 мм в тонком, среднем и грубом рядах (https://www.iso.org/standard/4183.html). Какой ряд каждая программа берёт по умолчанию: not verified.

## 4. Зеркальные и парные (правые/левые) детали

- В SolidWorks есть отдельная тема о создании версий деталей и компонентов сборки с противоположной «рукой», а также «Comparing Types of Mirror Components» (https://help.solidworks.com/2020/English/solidworks/sldworks/t_Mirror_Creating_Opposite-Hand_Versions.htm, https://help.solidworks.com/2024/English/SolidWorks/sldworks/c_MirrorComp_compare_mirror_types.htm). Видны только заголовки, содержание not verified.
- Связано ли зеркальное отражение с оригиналом и что остаётся незеркальным (крепёж, текст): not verified. Практика, как её знает автор: зеркальная деталь — это отдельная позиция со своим номером; подтвердить, прежде чем полагаться.

## 5. Чертежи

Виды из модели, многолистовые чертежи, GD&T по ISO 1101 с CZ, многоязычные основные надписи и таблицы спецификаций: not verified ни в одной программе за этот проход. Подтверждено лишь, что чертежи SolidWorks могут содержать таблицу cut list сварной конструкции и таблицу швов, обе по шаблону (https://3dswym.3dexperience.3ds.com/wiki/solidworks-news-info/working-with-weldments-solidpractices_hrBTtWa2QNaDQPwQVtljAw). В Creo Elements/Direct есть модуль Annotation (https://support.ptc.com/help/creo/ced_modeling/r20.6.0.0/en/ced_modeling/OSDM_Annotation/am_overview.html; содержание не прочитано).

## 6. Жизненный цикл и PDM

| Система | Найденные факты |
|---|---|
| Autodesk Vault | Определения жизненного цикла задают безопасность и поведение для каждого состояния; примеры состояний: Work in Progress, Design Check, Review, Released, Obsolete. Версии создаются при каждом check-in (возврате файла) и смене состояния; ревизии — это сознательные метки вех. Released/Obsolete могут быть под контролем очистки (purge). Переходы могут требовать критериев и автоматически повышать ревизию (https://help.autodesk.com/cloudhelp/2025/ENU/Vault-HaveYouTried/files/GUID-A225776F-F9E8-43B7-911F-16800E34E07E.htm). Жизненные циклы редактируют только администраторы (https://help.autodesk.com/cloudhelp/Help/ENU/Vault/files/GUID-63CE799F-5E53-417C-9A6E-3F1987943D83.htm). |
| Windchill | Жизненный цикл по умолчанию включает In Work, Under Review, Released; состояние — объект всей системы, и к нему можно привязать правила доступа (https://support.ptc.com/help/wnc/r12.0.2.0/en/Windchill_Help_Center/LCChp_LifeCycleStates.html). |
| Onshape | Check-out (блокировки файла) нет; кандидат на выпуск идёт в Pending, затем Released или Rejected, а Obsolete — для выведенных позиций. Каждый выпуск — неизменяемая версия, работа продолжается параллельно, пользователи получают уведомления о новых утверждённых ревизиях (https://cad.onshape.com/help/Content/Release/release_management.htm). |
| SolidWorks PDM | Рабочий процесс (workflow), состояния и ревизии настраивает администратор; уведомление при смене состояния есть (https://help.solidworks.com/2018/english/enterprisepdm/itemexplorer/c_states.htm; страница не прочитана, только заголовки). |
| Creo Elements/Direct Model Manager | Есть ревизии, статус и резервирование/снятие резерва данных (reserve/unreserve) (https://support.ptc.com/help/creo/ced_model_manager/r20.9/en/model_manager.html). |
| Teamcenter / NX | Статус выпуска и правила ревизий решают, какая ревизия загружается (https://support.sw.siemens.com/en-US/okba/PL8665530/Working;-Any-Status-does-not-load-the-latest-released-revision/index.html; только заголовок). |

Где используется (where-used) при изменении и кто может редактировать в каждом состоянии: Vault говорит, что безопасность задаётся по состояниям; подробности по остальным not verified. Файловые системы (Vault, SolidWorks PDM, Model Manager) используют check-out/reserve; Onshape использует версионную базу данных без блокировок.

## 7. Стандартные детали из деталей проекта

Not verified ни в одной программе.

## Что похоже на фактический стандарт

1. Деталь из листового металла = одна толщина, радиус гиба по умолчанию, правило гиба на деталь; развёртка выводится из согнутой модели.
2. Правило гиба предлагается как K-фактор, припуск, вычет плюс таблица по материалам.
3. Плоский DXF с отдельными слоями для контура реза, гиба вверх и гиба вниз, настраиваемыми пользователем.
4. Сварная конструкция = многотельная деталь с библиотекой профилей или сборка; косметические швы по умолчанию.
5. Cut list группирует одинаковые тела и одновременно служит производственной спецификацией.
6. Обработка после сварки хранится как отдельное состояние или конфигурация сварной конструкции.
7. Библиотека крепежа плюс автоматическая вставка; диаметры под зазор из рядов ISO 273.
8. Жизненный цикл: In Work, Review, Released, Obsolete, с переходами, заданными администратором, и правами по состояниям.
9. Версии автоматически при каждом сохранении; ревизии только при выпуске.
10. Выпущенные данные неизменяемы; изменения создают новую ревизию и уведомляют пользователей.
