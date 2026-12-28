use super::pick::{Look, MASK};
use super::{tensor, Seen, DEEP};
use crate::objects::engine::ort::{more, Model, Node, Runtime, Tensor};
use std::path::Path;
use std::rc::Rc;

// The decoder works out four answers and gives back the one it likes best. These are all four, with what it thinks
// of each and the note that belongs to it. The names on the right are those in its file.
const ALL: [&str; 3] = ["all_masks", "all_scores", "all_notes"];

fn all_four() -> Vec<u8> {
    let as_float = |takes, gives| Node {
        does: "Cast",
        takes,
        gives,
        with: Some(("to", 1)),
    };
    let layer = |takes, gives| Node {
        does: "Gemm",
        takes,
        gives,
        with: Some(("transB", 1)),
    };
    let relu = |takes, gives| Node {
        does: "Relu",
        takes,
        gives,
        with: None,
    };
    let nodes = [
        as_float(&["/Reshape_2_output_0"], ALL[0]),
        as_float(&["/Gather_7_output_0"], ALL[1]),
        layer(
            &[
                "/Gather_13_output_0",
                "/object_pointer_proj/proj_in/MatMul_output_0_weight",
                "model.object_pointer_proj.proj_in.bias",
            ],
            "own_1",
        ),
        relu(&["own_1"], "own_2"),
        layer(
            &[
                "own_2",
                "/object_pointer_proj/layers.0/MatMul_output_0_weight",
                "model.object_pointer_proj.layers.0.bias",
            ],
            "own_3",
        ),
        relu(&["own_3"], "own_4"),
        layer(
            &[
                "own_4",
                "/object_pointer_proj/proj_out/MatMul_output_0_weight",
                "model.object_pointer_proj.proj_out.bias",
            ],
            "own_5",
        ),
        as_float(&["own_5"], ALL[2]),
    ];
    more(&nodes, &ALL)
}

// The part of the model that draws the masks.
pub struct Decoder(Model);

pub struct Answer {
    // The one the model likes best.
    pub own: Look,
    // Above 0 the thing can be seen.
    pub there: f32,
    // From the smallest part to the whole thing, when somebody wants them.
    pub all: Vec<Look>,
}

// What to ask with when nobody points at anything, as in all pictures that follow.
pub const NOWHERE: [f32; 3] = [0.0, 0.0, -1.0];

impl Decoder {
    pub fn open(of: &Rc<Runtime>, file: &Path) -> Result<Decoder, String> {
        Model::open(of, file, &all_four()).map(Decoder)
    }

    // `at` has rows of three: a place in points of the model's picture, and what it says. 1 is on the thing, 0 beside
    // it, 2 and 3 are the corners of a box. `all`: whether somebody wants all four answers.
    pub fn answer(
        &self,
        seen: &Seen,
        on: &Tensor,
        at: &[[f32; 3]],
        all: bool,
    ) -> Result<Answer, String> {
        let many = at.len() as i64;
        let places = at.iter().flat_map(|p| [p[0], p[1]]).collect();
        let labels = at.iter().map(|p| p[2]).collect();
        let mut names = vec![
            "low_res_mask",
            "iou",
            "object_pointer",
            "object_score_logits",
        ];
        names.extend(ALL.iter().filter(|_| all));
        let got = self.0.run(
            &[
                ("feats0", &seen[0]),
                ("feats1", &seen[1]),
                ("feats2_cond", on),
                ("input_points", &tensor(&[1, 1, many, 2], places)),
                ("input_labels", &tensor(&[1, 1, many], labels)),
            ],
            &names,
        )?;
        let looks = |t: &[Tensor]| -> Vec<Look> {
            let masks = t[0].data.chunks_exact(MASK * MASK);
            let rows = masks.zip(&t[1].data).zip(t[2].data.chunks_exact(DEEP));
            rows.map(|((mask, score), note)| Look {
                mask: mask.to_vec(),
                score: *score,
                note: note.to_vec(),
            })
            .collect()
        };
        const LITTLE: &str = "The model gave too little.";
        Ok(Answer {
            own: looks(&got[..3]).into_iter().next().ok_or(LITTLE)?,
            there: *got[3].data.first().ok_or(LITTLE)?,
            all: got.get(4..7).map(looks).unwrap_or_default(),
        })
    }
}
