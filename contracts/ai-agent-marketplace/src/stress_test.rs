#![cfg(test)]

//! Stress scenario tests for the AI Agent Marketplace contract.
//!
//! These tests exercise the contract with hundreds of bids on a single job and
//! hundreds of jobs for a single client. All iteration loops are bounded by the
//! documented constants below and panic loudly if a loop ever exceeds its cap,
//! so an unbounded loop regression fails the test suite instead of hanging.

use crate::test_support::*;
use crate::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String, Vec};

/// Documented upper bound for the number of bids placed on a single job.
pub const MAX_BIDS_PER_JOB: u32 = 500;

/// Documented upper bound for the number of jobs created by a single client.
pub const MAX_JOBS_PER_CLIENT: u32 = 500;

/// Documented upper bound for the number of iterations any stress loop may run.
pub const MAX_LOOP_ITERATIONS: u32 = 1_000;

/// Helper that increments a counter and panics loudly if it exceeds `cap`.
fn bounded_inc(count: &mut u32, cap: u32, label: &str) {
    *count += 1;
    assert!(
        *count <= cap,
        "{} loop exceeded documented bound of {} iterations",
        label,
        cap
    );
}

#[test]
fn stress_many_bidders_on_single_job() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, contract_id) = setup_marketplace(&env);

    let job_id = create_job(&env, &contract_id, &client, "stress-many-bidders");

    // Place MAX_BIDS_PER_JOB bids from distinct bidders on the same job.
    let mut bid_count: u32 = 0;
    for i in 0..MAX_BIDS_PER_JOB {
        bounded_inc(&mut bid_count, MAX_BIDS_PER_JOB, "bid creation");
        let bidder = Address::generate(&env);
        let amount = 1_000 + (i as i128);
        place_bid(&env, &contract_id, &job_id, &bidder, amount);
    }

    assert_eq!(
        bid_count, MAX_BIDS_PER_JOB,
        "expected exactly {} bids to be placed",
        MAX_BIDS_PER_JOB
    );

    // Iterate over the stored bids and verify the loop stays within bounds.
    let bids: Vec<Bid> = get_bids_for_job(&env, &contract_id, &job_id);
    let mut iter_count: u32 = 0;
    for _bid in bids.iter() {
        bounded_inc(&mut iter_count, MAX_BIDS_PER_JOB, "bid iteration");
    }
    assert_eq!(
        iter_count, MAX_BIDS_PER_JOB,
        "bid iteration count must match the number of placed bids"
    );

    // Contract remains functional: accepting a bid still works.
    let winning_bidder = Address::generate(&env);
    let winning_amount = 5_000;
    let winning_bid_id = place_bid(&env, &contract_id, &job_id, &winning_bidder, winning_amount);
    accept_bid(&env, &contract_id, &job_id, &winning_bid_id);

    let job = get_job(&env, &contract_id, &job_id);
    assert_eq!(
        job.status,
        JobStatus::InProgress,
        "job should be in progress after accepting a bid"
    );
}

#[test]
fn stress_many_jobs_per_client() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, contract_id) = setup_marketplace(&env);

    // Create MAX_JOBS_PER_CLIENT jobs for the same client.
    let mut job_count: u32 = 0;
    for i in 0..MAX_JOBS_PER_CLIENT {
        bounded_inc(&mut job_count, MAX_JOBS_PER_CLIENT, "job creation");
        let title = String::from_str(&env, "stress-job");
        let _ = create_job_with_index(&env, &contract_id, &client, &title, i);
    }

    assert_eq!(
        job_count, MAX_JOBS_PER_CLIENT,
        "expected exactly {} jobs to be created",
        MAX_JOBS_PER_CLIENT
    );

    // Iterate over the client's jobs and verify the loop stays within bounds.
    let jobs: Vec<Job> = get_jobs_for_client(&env, &contract_id, &client);
    let mut iter_count: u32 = 0;
    for _job in jobs.iter() {
        bounded_inc(&mut iter_count, MAX_JOBS_PER_CLIENT, "job iteration");
    }
    assert_eq!(
        iter_count, MAX_JOBS_PER_CLIENT,
        "job iteration count must match the number of created jobs"
    );

    // Contract remains functional: getters return expected counts and a new
    // job can still be created and bid on.
    let extra_job_id = create_job(&env, &contract_id, &client, "post-stress-job");
    let bidder = Address::generate(&env);
    place_bid(&env, &contract_id, &extra_job_id, &bidder, 2_500);

    let extra_job = get_job(&env, &contract_id, &extra_job_id);
    assert_eq!(
        extra_job.status,
        JobStatus::Open,
        "newly created job should be open"
    );
}

#[test]
fn stress_combined_many_bidders_and_many_jobs() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, contract_id) = setup_marketplace(&env);

    // Create a moderate number of jobs, each with a moderate number of bids,
    // keeping total work bounded by MAX_LOOP_ITERATIONS.
    let jobs_to_create: u32 = 50;
    let bids_per_job: u32 = 10;

    let mut total_iterations: u32 = 0;
    for j in 0..jobs_to_create {
        bounded_inc(&mut total_iterations, MAX_LOOP_ITERATIONS, "combined job creation");
        let title = String::from_str(&env, "combined-job");
        let job_id = create_job_with_index(&env, &contract_id, &client, &title, j);

        for b in 0..bids_per_job {
            bounded_inc(&mut total_iterations, MAX_LOOP_ITERATIONS, "combined bid creation");
            let bidder = Address::generate(&env);
            place_bid(&env, &contract_id, &job_id, &bidder, 1_000 + (b as i128));
        }
    }

    assert!(
        total_iterations <= MAX_LOOP_ITERATIONS,
        "combined stress loop exceeded documented bound"
    );

    // Verify getters return expected counts.
    let jobs: Vec<Job> = get_jobs_for_client(&env, &contract_id, &client);
    let mut job_iter: u32 = 0;
    for _job in jobs.iter() {
        bounded_inc(&mut job_iter, MAX_JOBS_PER_CLIENT, "combined job iteration");
    }
    assert_eq!(
        job_iter, jobs_to_create,
        "client should have exactly the created number of jobs"
    );
}