// add-ons: everything that is not the core of the program (sketch, bodies, tree, files)
// lives in a folder of its own here, one folder per add-on. The core may call an add-on;
// an add-on uses the kernel and the plain types of the core, never the window.
//
//   sheet/    sheet metal: flanges on single sides of a plate (more of the sheet code still
//             lies in doc.rs, model.rs and the panels and will move here step by step)
pub mod sheet;
