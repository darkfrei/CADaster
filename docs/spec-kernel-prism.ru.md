Русская копия файла spec-kernel-prism.md. Основная версия — английская.

# cadaster-kernel, блок 1: призматические тела и сквозные отверстия

Clean room (с чистого листа). Вы пишете этот крейт только по этому тексту. НЕ открывайте никакие файлы в
/home/claude/ref, /home/claude/exp, ~/.cargo/registry или исходники любого другого CAD-ядра и не
ищите в интернете исходный код ядер. Можно запускать OpenCascade как чёрный ящик через
`python3 /home/claude/cadaster/tools/check_step.py file.step` (он печатает solids, faces, valid,
volume, area), чтобы судить собственный вывод STEP.

Крейт: /home/claude/cadaster/crates/kernel, имя `cadaster-kernel`, edition 2021, без
зависимостей, `#![forbid(unsafe_code)]`. Единицы — мм. Z вверх.

## Зачем
САПР листового металла всю жизнь работает с пластинами с сотнями отверстий. Эталонные ядра
медленны именно там: добавление ОДНОГО отверстия в пластину, где их уже 400, занимает 190 мс в
OpenCascade и 5.7 с в другом ядре, потому что они заново смотрят на каждую грань. Наше правило: операция
затрагивает только те грани, которые меняет; нетронутые грани никогда не посещаются.

## Модель данных (публичная, снаружи только для чтения)
Настоящая граничная модель (boundary model), а не особая структура «пластина», потому что последующие блоки добавляют операции:
- `Body { vertices, edges, faces }` как плоские массивы; id — это индексы (обёртки `u32`).
- вершина: точка `[f64; 3]`.
- ребро: `Line { from, to }` или `Circle { center, axis, radius }` (полная окружность, замкнутая, с
  одной вершиной шва) с его вершинами. Дуги придут в следующем блоке; оставьте место в enum.
- грань: поверхность (`Plane { origin, normal }` или `Cylinder { origin, axis, radius }`), один
  внешний контур (loop) и любое число внутренних; контур — это список (ребро, reversed) по порядку.
  Материал лежит на стороне, противоположной нормали (нормаль смотрит из тела); цилиндрическая грань
  отверстия имеет `outward: false` или эквивалентный флаг: скажите, что вы выбрали.
- id существующих граней, рёбер и вершин никогда не меняются, когда операция добавляет новое.

## Функции (жёсткий API; добавляйте, никогда не меняйте)
```rust
pub enum Outline { Path(Vec<[f64; 2]>), Circle { center: [f64; 2], radius: f64 } }
pub fn prism(outer: &Outline, holes: &[Outline], height: f64) -> Result<Body, Refusal>;
impl Body {
    /// a round hole along Z through the whole body at (x, y). allowed when the circle lies
    /// strictly inside one top and one bottom planar face (same outline above and below) and
    /// keeps a gap > 1e-7 from every loop of those two faces. touches only those two faces.
    pub fn through_hole(&mut self, center: [f64; 2], radius: f64) -> Result<FaceId, Refusal>;
    pub fn volume(&self) -> f64;      // exact for planes and cylinders, no meshing
    pub fn area(&self) -> f64;
    pub fn check(&self) -> Result<(), Refusal>;   // every edge used exactly twice, loops closed
    pub fn mesh(&self, chord: f64) -> Mesh;       // watertight, shared points on shared edges
    pub fn step(&self, name: &str) -> String;     // ISO 10303-21, see below
}
pub struct Mesh { pub points: Vec<[f64; 3]>, pub triangles: Vec<[u32; 3]>, pub face_of: Vec<u32>, pub edges: Vec<Vec<u32>> }
```
`prism`: контур на плоскости z = 0, вытянутый до z = height. Принимается любое направление обхода ломаной (path). Результат
для ломаной с n углами без отверстий: n + 2 граней. Каждое отверстие-Path с k
углами добавляет k граней, каждое отверстие-Circle добавляет 1 грань. Внешний Circle даёт 3 грани.
`Mesh.edges`: каждое ребро тела как ломаная из индексов точек (для рисования).
`Mesh.face_of[i]`: грань треугольника i. Треугольники идут против часовой стрелки, если смотреть снаружи.

## Отказы (типизированный enum, тело при ошибке не затронуто)
NotFinite, NotPositive (height, radius), TooFewPoints, ZeroLengthSide, SelfCrossing (ломаная,
которая пересекает или касается себя), HoleOutside (отверстие не строго внутри внешнего контура),
HolesTouch (два отверстия пересекаются, касаются или одно внутри другого), NoSuchFace, а для
through_hole: NotInsideFace, TooCloseToEdge. Допуск для «касаться»: 1e-7 мм.

## Вывод STEP
Заголовок схемы `AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }`, одно изделие (product) с именем `name`, мм,
радианы, один MANIFOLD_SOLID_BREP в ADVANCED_BREP_SHAPE_REPRESENTATION, грани как
ADVANCED_FACE на PLANE / CYLINDRICAL_SURFACE, FACE_OUTER_BOUND и FACE_BOUND, EDGE_LOOP,
ORIENTED_EDGE, EDGE_CURVE на LINE / CIRCLE, VERTEX_POINT. Числа с полной точностью
(самый короткий текст, читающийся обратно в тот же f64, всегда с точкой). Судья должен напечатать
`solids 1 ... valid True` и объём в пределах 1e-9 относительно `Body::volume`.

## Цели по скорости (релизная сборка, одно ядро; печатайте их из `cargo run --release --example bench`)
Одна строка на измерение, ровно такого вида: `bench <name> <milliseconds>`
- `prism_400`: prism прямоугольника 240 x 200 с круглыми отверстиями 20 x 20 с r = 3, шаг 10: меньше 5 мс
- `prism_1600`: 440 x 400 с отверстиями 40 x 40: меньше 20 мс (то есть никакой проверки отверстий «всех со всеми»)
- `hole_into_400`: through_hole(r = 5) в (220, 100) в тело prism_400: меньше 0.05 мс
- `mesh_400`: mesh(0.05) тела prism_400: меньше 60 мс
- `step_400`: step() тела prism_400: меньше 20 мс
- `volume_400`: меньше 0.05 мс
Бенчмарк также должен записать /tmp/kernel_400.step (тело prism_400 после hole_into_400) и
/tmp/kernel_l.step (Г-образная ломаная 60 x 40 с вырезом 20 x 20, круглым отверстием r = 4 и
квадратным отверстием 6 x 6, высота 10).

## Тесты, которые вы должны написать (cargo test --release, все зелёные)
- объёмы по замкнутым формулам (бокс, цилиндр, пластина с отверстиями, Г-образная форма), относительно 1e-12
- числа граней, рёбер, вершин; проверка Эйлера через `check()`
- каждый отказ выше, каждый со случаем, который его вызывает, и тело не изменено после него
- сетка: замкнута (каждое ребро сетки используется ровно двумя треугольниками), объём со знаком в пределах
  ошибки хорды от `volume()`, для пластины с круглым отверстием и отверстием-ломаной
- 200 случайных пластин (ваш собственный генератор с seed): случайный прямоугольник, случайные непересекающиеся
  круглые отверстия, одни добавлены через `prism`, другие через `through_hole`; оба способа должны давать одинаковые
  объём, площадь и число граней
- отверстие после отверстия после отверстия (id прежних граней остаются теми же)

## Стиль
Комментарии на английском, строчными, простой ASCII. Маленькие функции. Ни одного файла больше 500 строк: разбейте
на модули (например model.rs, prism.rs, hole.rs, measure.rs, mesh.rs, step.rs,
refusal.rs). Напишите crates/kernel/PASSPORT.md, не больше 2 КБ: что крейт принимает, даёт,
отклоняет и какие решения вы приняли там, где этот текст оставлял выбор.

## Отчёт
Вывод `cargo test --release` (итоговая строка), бенчмарка и судьи по обоим
файлам STEP. Скажите прямо, какие цели вы не достигли и чего не проверили.
