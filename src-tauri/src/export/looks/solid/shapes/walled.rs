use super::super::last::{Last, Same};
use super::super::place::{by, lean, Place};
use super::super::scene::Mesh;
use std::sync::Arc;

type One = (Same, Same, Place);

// One body with another one left out of it: `place` takes the inner one to where it is in the outer one.
pub fn walled(outer: &Arc<Mesh>, inner: &Arc<Mesh>, place: Place) -> Arc<Mesh> {
    static KEPT: Last<One, Arc<Mesh>> = Last::new(64);
    let key = (Same(outer.clone()), Same(inner.clone()), place);
    KEPT.of(key, |(outer, inner, place)| made(&outer.0, &inner.0, place))
}

fn made(outer: &Mesh, inner: &Mesh, place: &Place) -> Arc<Mesh> {
    let mut m = Mesh {
        uv: vec![],
        ..outer.clone()
    };
    let (from, leaning) = (m.points.len() as u32, place.leaning());
    m.points.extend(inner.points.iter().map(|p| place.put(*p)));
    let turned = inner.normals.iter().map(|n| by(lean(&leaning, *n), -1.0));
    m.normals.extend(turned);
    let turned = |f: &[u32; 3]| match place.mirrored() {
        true => [f[0], f[1], f[2]],
        false => [f[0], f[2], f[1]],
    };
    m.faces
        .extend(inner.faces.iter().map(|f| turned(f).map(|i| i + from)));
    Arc::new(m)
}
