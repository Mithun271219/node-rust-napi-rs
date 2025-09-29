#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Skill struct
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Skill {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, alias = "yearOfExperience")]
    year_of_experience: Option<String>,
    #[serde(default, alias = "isMandatory")]
    is_mandatory: bool,
}

/// Human skill struct
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HumanSkill {
    #[serde(default)]
    name: Option<String>,
}

/// Language struct
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Language {
    #[serde(default)]
    name: Option<String>,
}

/// Passport struct
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Passport {
    #[serde(default, alias = "hardSkills")]
    hard_skills: Vec<Skill>,
    #[serde(default, alias = "humanSkills")]
    human_skills: Vec<HumanSkill>,
    #[serde(default)]
    language: Vec<Language>,
    #[serde(default)]
    earning: Option<f64>,
    #[serde(default, alias = "employmentType")]
    employment_type: Vec<String>,
}

/// Job struct
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Job {
    id: Option<Value>,
    title: Option<String>,
    #[serde(default, alias = "hardSkills")]
    hard_skills: Vec<Skill>,
    #[serde(default, alias = "humanSkills")]
    human_skills: Vec<HumanSkill>,
    #[serde(default)]
    language: Vec<Language>,
    #[serde(default, alias = "minEarning")]
    min_earning: Option<f64>,
    #[serde(default, alias = "maxEarning")]
    max_earning: Option<f64>,
    #[serde(default, alias = "employmentType")]
    employment_type: Option<String>,
}

/// Individual job result
#[derive(Debug, Clone, Serialize, Deserialize)]
struct JobResult {
    #[serde(alias = "jobId")]
    job_id: Option<Value>,
    #[serde(alias = "jobTitle")]
    job_title: Option<String>,
    #[serde(alias = "matchedPassports")]
    matched_passports: usize,
}

/// Result struct to match JavaScript expectations
#[derive(Debug, Clone, Serialize, Deserialize)]
struct MatchingResult {
    #[serde(alias = "totalMatched")]
    total_matched: usize,
    #[serde(alias = "jobsProcessed")]
    jobs_processed: usize,
    #[serde(alias = "passportsProcessed")]
    passports_processed: usize,
    #[serde(alias = "matchedJobs")]
    matched_jobs: Vec<JobResult>,
}

// YOE array
const YOE: [&str; 5] = [
    "1 - 2 years",
    "2 - 3 years",
    "3 - 5 years",
    "5 - 10 years",
    "More than 10 years",
];

#[inline]
fn yoe_index(s: &str) -> usize {
    YOE.iter().position(|&x| x == s).unwrap_or(0)
}

/// Optimized passport indexing for fast lookups
struct PassportIndex<'a> {
    // Map skill name -> Vec<(passport_index, yoe_level)>
    hard_skills: HashMap<String, Vec<(usize, usize)>>,
    // Map human skill name -> Vec<passport_index>
    human_skills: HashMap<String, Vec<usize>>,
    // Map language name -> Vec<passport_index>
    languages: HashMap<String, Vec<usize>>,
    // Reference to original passports for other checks
    passports: &'a [Passport],
}

impl<'a> PassportIndex<'a> {
    fn new(passports: &'a [Passport]) -> Self {
        let mut hard_skills: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        let mut human_skills: HashMap<String, Vec<usize>> = HashMap::new();
        let mut languages: HashMap<String, Vec<usize>> = HashMap::new();

        for (passport_idx, passport) in passports.iter().enumerate() {
            // Index hard skills
            for skill in &passport.hard_skills {
                if let Some(ref name) = skill.name {
                    let normalized_name = name.trim().to_lowercase();
                    let yoe = skill
                        .year_of_experience
                        .as_ref()
                        .map(|s| yoe_index(s.trim()))
                        .unwrap_or(0);

                    hard_skills
                        .entry(normalized_name)
                        .or_default()
                        .push((passport_idx, yoe));
                }
            }

            // Index human skills
            for skill in &passport.human_skills {
                if let Some(ref name) = skill.name {
                    let normalized_name = name.trim().to_lowercase();
                    human_skills
                        .entry(normalized_name)
                        .or_default()
                        .push(passport_idx);
                }
            }

            // Index languages
            for lang in &passport.language {
                if let Some(ref name) = lang.name {
                    let normalized_name = name.trim().to_lowercase();
                    languages
                        .entry(normalized_name)
                        .or_default()
                        .push(passport_idx);
                }
            }
        }

        PassportIndex {
            hard_skills,
            human_skills,
            languages,
            passports,
        }
    }

    fn find_matching_passports(&self, job: &Job) -> usize {
        let total_passports = self.passports.len();

        // Start with all passport indices
        let mut candidate_indices: Vec<bool> = vec![true; total_passports];
        let mut remaining_count = total_passports;

        // Filter by mandatory hard skills (most selective first)
        let mandatory_skills: Vec<_> = job
            .hard_skills
            .iter()
            .filter(|s| s.is_mandatory)
            .collect();

        if !mandatory_skills.is_empty() {
            for job_skill in mandatory_skills {
                if let Some(ref skill_name) = job_skill.name {
                    let normalized_name = skill_name.trim().to_lowercase();
                    let required_yoe = job_skill
                        .year_of_experience
                        .as_ref()
                        .map(|s| yoe_index(s.trim()))
                        .unwrap_or(0);

                    if let Some(passport_skills) = self.hard_skills.get(&normalized_name) {
                        // Mark passports that don't have this skill or sufficient experience
                        for passport_idx in 0..total_passports {
                            if candidate_indices[passport_idx] {
                                let has_skill = passport_skills
                                    .iter()
                                    .any(|(idx, yoe)| *idx == passport_idx && *yoe >= required_yoe);

                                if !has_skill {
                                    candidate_indices[passport_idx] = false;
                                    remaining_count -= 1;
                                }
                            }
                        }
                    } else {
                        // No passports have this skill
                        return 0;
                    }

                    if remaining_count == 0 {
                        return 0;
                    }
                }
            }
        }

        // Filter by human skills
        for job_skill in &job.human_skills {
            if let Some(ref skill_name) = job_skill.name {
                let normalized_name = skill_name.trim().to_lowercase();

                if let Some(passport_indices) = self.human_skills.get(&normalized_name) {
                    let passport_set: std::collections::HashSet<usize> =
                        passport_indices.iter().cloned().collect();

                    for passport_idx in 0..total_passports {
                        if candidate_indices[passport_idx] && !passport_set.contains(&passport_idx)
                        {
                            candidate_indices[passport_idx] = false;
                            remaining_count -= 1;
                        }
                    }
                } else {
                    // No passports have this human skill
                    return 0;
                }

                if remaining_count == 0 {
                    return 0;
                }
            }
        }

        // Filter by languages
        for job_lang in &job.language {
            if let Some(ref lang_name) = job_lang.name {
                let normalized_name = lang_name.trim().to_lowercase();

                if let Some(passport_indices) = self.languages.get(&normalized_name) {
                    let passport_set: std::collections::HashSet<usize> =
                        passport_indices.iter().cloned().collect();

                    for passport_idx in 0..total_passports {
                        if candidate_indices[passport_idx] && !passport_set.contains(&passport_idx)
                        {
                            candidate_indices[passport_idx] = false;
                            remaining_count -= 1;
                        }
                    }
                } else {
                    // No passports have this language
                    return 0;
                }

                if remaining_count == 0 {
                    return 0;
                }
            }
        }

        // Filter by earnings and employment type (only check remaining candidates)
        if job.min_earning.is_some()
            || job.max_earning.is_some()
            || job.employment_type.is_some()
        {
            for passport_idx in 0..total_passports {
                if candidate_indices[passport_idx] {
                    let passport = &self.passports[passport_idx];

                    // Check earnings
                    if let Some(min_earning) = job.min_earning {
                        if passport.earning.unwrap_or(0.0) < min_earning {
                            candidate_indices[passport_idx] = false;
                            remaining_count -= 1;
                            continue;
                        }
                    }

                    if let Some(max_earning) = job.max_earning {
                        if passport.earning.unwrap_or(0.0) > max_earning {
                            candidate_indices[passport_idx] = false;
                            remaining_count -= 1;
                            continue;
                        }
                    }

                    // Check employment type
                    if let Some(ref job_emp_type) = job.employment_type {
                        let has_emp_type = passport.employment_type.iter().any(|emp_type| {
                            emp_type.trim().eq_ignore_ascii_case(job_emp_type.trim())
                        });

                        if !has_emp_type {
                            candidate_indices[passport_idx] = false;
                            remaining_count -= 1;
                        }
                    }
                }
            }
        }

        remaining_count
    }
}

/// Optimized core matching logic
fn compute_matches_rust(jobs: &[Job], passports: &[Passport]) -> MatchingResult {
    // Build index once
    let passport_index = PassportIndex::new(passports);

    // Process jobs
    let job_results: Vec<JobResult> = jobs
        .iter()
        .map(|job| {
            let matched_count = passport_index.find_matching_passports(job);

            JobResult {
                job_id: job.id.clone(),
                job_title: job.title.clone(),
                matched_passports: matched_count,
            }
        })
        .collect();

    let total_matched: usize = job_results.iter().map(|jr| jr.matched_passports).sum();

    MatchingResult {
        total_matched,
        jobs_processed: jobs.len(),
        passports_processed: passports.len(),
        matched_jobs: job_results,
    }
}

/// NAPI-RS exported function
#[napi]
pub fn compute_matches(jobs_json: String, passports_json: String) -> Result<String> {
    // Validate inputs
    if jobs_json.trim().is_empty() {
        return Err(Error::from_reason("Jobs JSON cannot be empty"));
    }
    if passports_json.trim().is_empty() {
        return Err(Error::from_reason("Passports JSON cannot be empty"));
    }

    // Parse jobs
    let jobs: Vec<Job> = serde_json::from_str(&jobs_json).map_err(|e| {
        eprintln!("Job deserialization error: {}", e);
        Error::from_reason(format!("Invalid jobs JSON format: {}", e))
    })?;

    // Parse passports
    let passports: Vec<Passport> = serde_json::from_str(&passports_json).map_err(|e| {
        eprintln!("Passport deserialization error: {}", e);
        Error::from_reason(format!("Invalid passports JSON format: {}", e))
    })?;

    eprintln!(
        "Successfully parsed {} jobs and {} passports",
        jobs.len(),
        passports.len()
    );

    // Compute matches
    let results = compute_matches_rust(&jobs, &passports);

    // Serialize results
    let json_result = serde_json::to_string(&results).map_err(|e| {
        eprintln!("Serialization error: {}", e);
        Error::from_reason(format!("Failed to serialize results: {}", e))
    })?;

    eprintln!(
        "Generated results: {} total matches across {} jobs",
        results.total_matched, results.jobs_processed
    );

    Ok(json_result)
}