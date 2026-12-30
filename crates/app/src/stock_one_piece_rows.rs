//! The rows of `stock_one_piece`: the ones by its own reading, then what the other readings add (#9946). A setup can
//! be compared with two others then, so a material that ends one row can make the other one. This says which stocks
//! need it together.
//! Provenance: our own rule.

use super::words::{list, verb};
use super::{Piece, Said, metal, roots, split};
use crate::tools::WorkMaterial;

/// The pieces with a row by the reading in `said`, and then each one by `more` that says something new.
pub(super) fn rows(said: &[Said], more: &[metal::Reading]) -> Vec<Piece> {
    let found = |mut all: Vec<Said>| {
        let of = roots(&all);
        for i in 0..all.len() {
            all[i].shared_with = (0..all.len()).find(|j| of[*j] != of[i] && all[*j].stock == all[i].stock).map(|j| all[j].setup.clone());
        }
        split(&all).into_iter().map(Piece).filter(|p| p.is_held() || !p.silent().is_empty()).collect::<Vec<_>>()
    };
    let mut out = found(said.to_vec());
    for reading in more {
        let all = said.iter().zip(reading).map(|(s, of)| Said { metal_of: of.clone(), ..s.clone() }).collect();
        let new: Vec<Piece> = found(all).into_iter().filter(|p| !p.says().iter().all(|pair| out.iter().any(|q| q.says().contains(pair)))).collect();
        out.extend(new);
    }
    out
}

impl Piece {
    /// What it says: each setup that differs with the one of [`Self::against`], or for a warning each silent one.
    pub(super) fn says(&self) -> Vec<(&str, Option<&str>)> {
        if !self.is_held() {
            return self.silent().into_iter().map(|s| (s.setup.as_str(), None)).collect();
        }
        self.differing().into_iter().map(|s| (s.setup.as_str(), self.against(s).map(|of| of.setup.as_str()))).collect()
    }

    /// The setups whose stocks all need `material`, where the ones of the piece ([`Self::to_change`]) are not
    /// enough: this piece stays in `rows`, or another one comes, by one of the readings.
    pub(super) fn needs(&self, material: WorkMaterial, said: &[Said], more: &[metal::Reading], before: &[Piece]) -> Option<String> {
        let (its, old): (Vec<_>, Vec<_>) = (self.says(), before.iter().flat_map(Self::says).collect());
        let mut on: Vec<&str> = self.to_change(material).into_iter().map(|s| s.stock.as_str()).collect();
        let enough = on.len();
        loop {
            let state = |s: &Said| Said { material: if on.contains(&s.stock.as_str()) { Some(material) } else { s.material }, ..s.clone() };
            let after = rows(&said.iter().map(state).collect::<Vec<_>>(), more);
            let bad = after.iter().filter(|p| p.says().iter().any(|pair| its.contains(pair) || !old.contains(pair)));
            let names: Vec<&str> = bad.flat_map(|p| &p.0).filter(|s| s.material != Some(material)).map(|s| s.setup.as_str()).collect();
            let new: Vec<&str> = said.iter().filter(|s| names.contains(&s.setup.as_str()) && !on.contains(&s.stock.as_str())).map(|s| s.stock.as_str()).collect();
            if new.is_empty() {
                break;
            }
            on.extend(new);
        }
        let all: Vec<&Said> = said.iter().filter(|s| on.contains(&s.stock.as_str()) && s.material != Some(material)).collect();
        let bare: Vec<&Said> = all.iter().copied().filter(|s| s.block.is_none()).collect();
        let first = if bare.is_empty() { String::new() } else { format!(" ({} {} a stock first)", list(&bare), verb(&bare, "needs", "need")) };
        (on.len() > enough).then(|| format!("{}{first}", list(&all)))
    }
}
