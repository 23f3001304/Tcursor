// What the page of the models is told.
use crate::card::Card;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Missing,
    // Some of it is there, and it can go on from there.
    Part,
    Waiting,
    Fetching,
    Failed,
    Ready,
}

#[derive(Serialize, Clone, Debug)]
pub struct Line {
    pub key: &'static str,
    pub bytes: u64,
    // How much of it is there.
    pub have: u64,
    pub state: State,
    // Why it failed.
    pub why: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct All {
    // INVARIANT: of two answers the one with the higher number knows more, in whatever order they come.
    pub nth: u64,
    pub packs: Vec<Line>,
    pub folder: PathBuf,
    // What is free on the disk of the folder, and on the graphics card, where it can be told.
    pub free: Option<u64>,
    pub card: Option<Card>,
    pub moving: bool,
    // Why the folder could not be moved.
    pub why: String,
}

#[derive(Clone, Debug)]
pub enum Now {
    All(All),
    // How far one thing is, from 0 to 1.
    Far(&'static str, f32),
}
