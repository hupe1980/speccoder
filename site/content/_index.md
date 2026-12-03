+++
title = "speccoder"
description = "Implement Spec Kit, OpenSpec and Kiro tasks in a git worktree. Review the acceptance tests, project checks and diff behind each verdict."
template = "index.html"

[extra]
faq = [
  { q = "Which projects can I use?", a = "Use a Git repository with Spec Kit, OpenSpec or Kiro specs. The integrations guide lists the tested release profiles and cc-sdd layouts." },
  { q = "Where does speccoder write changes?", a = "Implementation runs in a separate git worktree. Planning skills edit spec files in your checkout so you can review and commit them." },
  { q = "Which models can I use?", a = "Choose Anthropic, OpenAI, Amazon Bedrock or an OpenAI-compatible server. External agents can also implement tasks through ACP." },
  { q = "How do I try it without a model key?", a = "Run speccoder sample to replay a recorded task locally. Open speccoder ui to inspect the result." },
  { q = "Can another maintainer check my evidence?", a = "Yes. With signing configured, speccoder attest verify --branch checks task evidence offline using the reviewer’s trusted keys." },
]
+++
