use std::fs;
use std::path::Path;

use yaml_rust2::Yaml;

#[derive(Debug)]
pub struct GithubWorkflowStep<'a> {
    pub name: Option<&'a str>,
    pub uses: Option<&'a str>,
    pub working_directory: Option<&'a str>,
}

impl<'a> From<&'a Yaml> for GithubWorkflowStep<'a> {
    fn from(value: &'a Yaml) -> Self {
        Self {
            name: value["name"].as_str(),
            uses: value["uses"].as_str(),
            working_directory: value["working-directory"].as_str(),
        }
    }
}

#[derive(Debug)]
pub struct GithubWorkflowJob<'a> {
    pub yml_key: &'a str,
    pub name: Option<&'a str>,
    pub steps: Vec<GithubWorkflowStep<'a>>,
    pub if_cond: Option<&'a str>,
    pub defaults: &'a Yaml,
}

impl<'a> GithubWorkflowJob<'a> {
    /// Gets the project key out of the if-condition.
    pub fn if_condition_project_key(&self) -> Option<&'a str> {
        let text = self.if_cond?;
        let (_, text) = text.split_once("needs.delta.outputs.all")?;
        // At this point, we're expecting
        // "fromJson(needs.delta.outputs.all).wordle == 'true'"
        let text = text.trim().strip_prefix(")").unwrap();
        let text = text.trim().strip_prefix(".").unwrap();
        let text = text.trim().split_once('=').unwrap().0.trim();
        Some(text)
    }
}

/// Represents the data in a YAML file of a GitHub Workflow.
#[derive(Debug)]
pub struct GithubWorkflow<'a> {
    pub name: Option<&'a str>,
    pub needs: Option<Vec<&'a str>>,
    pub jobs: Option<Vec<GithubWorkflowJob<'a>>>,
    pub on: &'a Yaml,
}

impl<'a> From<&'a Yaml> for GithubWorkflow<'a> {
    fn from(value: &'a Yaml) -> Self {
        let mut z = Self {
            name: value["name"].as_str(),
            needs: None,
            jobs: None,
            on: &value["on"],
        };
        if let Some(yml_jobs) = value["jobs"].as_hash() {
            let mut jobs = Vec::with_capacity(yml_jobs.len());
            for (key, value) in yml_jobs {
                let yml_steps = value["steps"].as_vec().unwrap();
                jobs.push(GithubWorkflowJob {
                    yml_key: key.as_str().unwrap(),
                    name: value["name"].as_str(),
                    steps: yml_steps.into_iter().map(GithubWorkflowStep::from).collect(),
                    if_cond: value["if"].as_str(),
                    defaults: &value["defaults"],
                });
            }
            z.jobs = Some(jobs);
        }
        if let Some(yml_need) = value["needs"].as_str() {
            z.needs = Some(vec![yml_need])
        } else if let Some(yml_needs) = value["needs"].as_vec() {
            let mut needs = Vec::with_capacity(yml_needs.len());
            for i in 0..needs.len() {
                needs.push(yml_needs[i].as_str().unwrap());
            }
            z.needs = Some(needs)
        }
        z
    }
}

impl GithubWorkflow<'_> {
    pub fn jobs(&self) -> core::slice::Iter<'_, GithubWorkflowJob<'_>> {
        let Some(jobs) = &self.jobs else { return [].iter() };
        jobs.iter()
    }

    /// Checks that all steps with `uses` pointing to a github repo has is of
    /// a particular tagged version.
    pub fn assert_uses_version(&self, name: &'static str, version: &'static str) {
        let ender = format!("@{version}");
        for job in self.jobs() {
            for step in &job.steps {
                let Some(uses) = step.uses else { continue };
                let uses = uses.trim_start();
                if uses.starts_with(name) {
                    assert!(uses.ends_with(&ender), "Use \"{version}\" of {name}.");
                }
            }
        }
    }
}
