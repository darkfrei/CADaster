Русская копия файла spec-kernel-clashes.md. Основная версия — английская.

# cadaster-kernel, блок 13: где сложенный лист упирается сам в себя (`folded_clashes`)

Clean room (с чистого листа), как прежние блоки: работайте по этому тексту и по самому крейту (ваша
рабочая копия — /home/claude/work/kernel-b13; прежние спецификации лежат в
/home/claude/cadaster/docs/spec-kernel-*.md, блок 12 — это spec-kernel-flanges.md и
PASSPORT-folded.md). НЕ открывайте /home/claude/ref, /home/claude/exp, ~/.cargo/registry,
остальные крейты этого проекта, другие рабочие копии в /home/claude/work и исходники любого CAD-
ядра, и не ищите в интернете исходники ядер. Школьная геометрия — можно.
Судья — `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`;
OpenCascade для python — модуль `OCP` для ваших собственных проверок «чёрным ящиком» (например,
BRepExtrema_DistShapeShape между двумя экспортированными вами телами).

Правило остаётся: API только растёт; каждый существующий тест остаётся зелёным (сейчас 177); без
зависимостей; `#![forbid(unsafe_code)]`; никаких panic. Новый код — в src/folded_clash.rs
(вспомогательные src/folded_clash_*.rs), тесты — в tests/folded_clash.rs, текст паспорта дописывается
в PASSPORT-folded.md под новым заголовком; в существующих файлах — только строки `mod` / `pub use`
и, если нужно, `pub(crate)` на вспомогательных функциях блока 12 (перечислите каждое такое изменение).

## Зачем
`folded` (блок 12) отвечает `SelfOverlap`, когда две части сложенного листа упираются друг в
друга, но не КАКИЕ части и ГДЕ. Скоро человек будет свободно править контур каждого
плоского куска; когда куски сталкиваются, программа должна показать место и предложить подрезать
один кусок, другой или оба. Для этого ей нужен список столкновений.

## Новые типы и функция
```rust
/// one part of a folded sheet: the flat piece reached by going from the plate into
/// flange `path[0]`, from there into its flange `path[1]` and so on (an empty path is the
/// plate); `bend` true: not the flat piece itself but the bend that leads to it
#[derive(Clone, Debug, PartialEq)]
pub struct SheetPart {
    pub path: Vec<usize>,
    pub bend: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clash {
    pub first: SheetPart,
    pub second: SheetPart,
    /// how far apart the two parts are at their nearest; 0 when they touch or run into
    /// each other
    pub distance: f64,
    /// the nearest points of the two parts in space (the same point twice, a point of the
    /// common region, when they run into each other)
    pub at: [[f64; 3]; 2],
    /// the same two points in the coordinates of their flat pieces: (s, w) of the
    /// `outline` of that flange (for the plate: x, y); for a bend: s along the bend and
    /// the angle turned so far in degrees, 0 at the parent
    pub on: [[f64; 2]; 2],
    /// true: the parts run into each other (they share volume), false: they only come
    /// nearer than the clearance, or touch
    pub overlap: bool,
}

/// every pair of parts of the folded sheet that are not joined to each other and are
/// nearer than `clearance` (>= 0), nearest first. An empty list: the sheet is clear, and
/// with clearance 0 `folded` builds it. Parts that are joined (a piece and the bends that
/// start or end on it) are not compared, as in `folded`.
pub fn folded_clashes(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], clearance: f64) -> Result<Vec<Clash>, Refusal>;
```
Вход проверяется точно так же, как его проверяет `folded` (те же отказы для плохих чисел,
контуров, сторон, размахов, углов), только самоконтакт здесь не отказ, а
ответ. `clearance` не конечное число: NotFinite; меньше 0: NotPositive.

### Точность
- Два ПЛОСКИХ куска (пластина тоже считается): `distance`, `at` и `overlap` точны до 1e-9 мм
  (расстояние двух многогранников; разрежьте куски на выпуклые призмы, как в блоке 12, и
  возьмите ближайшую пару выпуклых частей методом GJK или любым точным способом, который вы можете доказать).
- Гиб против чего угодно: гиб можно заменить выпуклыми ломтиками. Тогда `distance` может быть
  меньше истины, но никогда не больше, и не более чем на 0.01 мм для радиусов до 100 мм
  (выберите ломтики так; укажите в паспорте достигнутую границу). `overlap` может быть true
  для пары, которая только касается в пределах этой границы, но никогда не false для пары с общим
  объёмом.
- Согласованность с `folded`: всякий раз, когда `folded` отвечает SelfOverlap на вход,
  у `folded_clashes(.., 0.0)` есть хотя бы одна запись; всякий раз, когда `folded_clashes(.., 1e-6)`
  пуст, `folded` не отвечает SelfOverlap. Проверьте оба направления на случайных входах.
- Одна запись на пару частей (ближайшее место этой пары), не больше 200 записей, самые
  близкие первыми; равные — в любом устойчивом порядке.
- Скорость: форма от заказчика (пластина 2000 x 400, три стенки, две кромки) меньше 20 мс
  в релизной сборке; 100 кусков меньше 2 с. Используйте ограничивающие параллелепипеды, чтобы пропускать далёкие пары.

## Тесты (tests/folded_clash.rs)
1. Случаи из блока 12, тест 5: соседние стенки полной длины -> одно столкновение между двумя
   ГИБАМИ, overlap true, `at` у угла; стенки, расширенные трапециями, которые сталкиваются
   -> столкновение между двумя стенками, overlap true; не доходящие друг до друга на 0.2 мм -> пусто при
   clearance 0.1, одна запись с distance 0.2 (с точностью 1e-9) при clearance 0.5, а `on` даёт
   точки, лежащие на обращённых друг к другу срезанных сторонах двух контуров.
2. Расстояния вручную: две стенки на противоположных сторонах пластины 100 x 60, наклонённые друг к
   другу (угол 120, достаточно длинные), так что их верхние кромки на известном расстоянии друг от друга;
   кромка, которая опускается к пластине (подгиб, hem): расстояние от кромки до пластины вручную.
3. Против OpenCascade: для 30 случайных входов, которые `folded` строит, возьмите два несоединённых плоских
   куска, постройте каждый отдельно (пластина и цепочка, ведущая к нему), обрежьте оба тела
   одним общим полупространством или боксом так, чтобы остались только два куска (выбирайте входы,
   где это возможно), и сравните BRepExtrema_DistShapeShape с `distance` (1e-6).
4. Правило согласованности выше на 2000 случайных входов блока 12 и на 2000 входов,
   сделанных так, чтобы сталкиваться (более высокие стенки, более широкие контуры).
5. Плохой вход: отказы `folded`, clearance NaN и меньше 0; мусор никогда не вызывает panic.
6. Границы скорости (как тест, который печатает времена и падает только выше 5-кратной
   границы, так как машина общая).

## Отчёт
Что вы построили, числа тестов (полный набор и ваш файл), каждое изменение существующих
файлов, достигнутая точность для гибов, что вы не смогли сделать. Только честные числа.

## Поправки, найденные при построении (Corrections found while building)

- Две стенки соседних сторон полной длины касаются друг друга только по линии в углу, поэтому `overlap` там false, а не true.
- Стенки, которые не доходят друг до друга на 0.2 мм в обоих направлениях, находятся на расстоянии 0.2 * sqrt(2) = 0.2828 мм, а не 0.2.
