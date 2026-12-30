//! Turning Point: when a coding agent fails, finds out whether the machine or the thinking broke, rolls back only
//! that, and hands back the newest workspace that passes checks the agent never saw.

pub mod agent;
pub mod challenge;
pub mod diff;
pub mod finish;
pub mod hands;
pub mod lab;
pub mod model;
pub mod record;
pub mod recover;
pub mod report;
pub mod scenarios;
pub mod selftest;
pub mod stats;
pub mod stop;
pub mod substrate;
pub mod talk;
pub mod tally;
pub mod task;
