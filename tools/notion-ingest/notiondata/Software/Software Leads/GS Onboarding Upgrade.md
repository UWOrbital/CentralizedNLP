---
title: "GS Onboarding Upgrade"
notion_id: "05e8a26d767783f2a03d01d211b845cd"
notion_url: "https://app.notion.com/p/uworbital/05e8a26d767783f2a03d01d211b845cd"
section: "Software"
path: "Software/Software Leads/GS Onboarding Upgrade.md"
---

Current GS Onboarding Tasks:

- Write a POST endpoint to create a command
- Write a DELETE endpoint to delete a command
- Configure logger
- Model validator for Pydantic <code>BaseModel</code>
- <code>Create delete command API function using Axios (see frontend/src/display/command_api.ts)</code>
- Delete commands from the backend (see <code>frontend/src/display/table.tsx</code>)
- Make form that allows users to create commands based on main commands received from the backend (see <code>frontend/src/input/command_input.tsx</code>)<code>l</code>

<p />

Core GS Features:

- Non-conventional naming for classes/functions/etc.
  - Non-conventional file structure
- Writing Pytests
- Creating/Updating Tables
  - Using alembic migrations to pin database schema
- Github CI/CD Workflow
- Docker stuff (keycloak, database, etc.)
- Data Wrappers
- Settings with pydantic <code>BaseSettings</code>
- Endpoints
- anything else? ya itll be challenging. i think we give a very simple repo template with the starter code without the GS bells and whistles. yeah i think the concept of GS is a little to overwhelming for new ppl, like a simple starter API for a todo list app or a url shortener to teach the concepts, and let them map it onto the GS repo. we could prob make the dev order of actions scale with difficulty, like starting with endpoints and working to docker and ci cd. we could do it like CS 136L with a pass threshold and a completion threshold, so they just need to pass and we also see whos really interested enough to complete
  - Nah this shld be fine, ppl took a while for the past onboarding last fall. this’ll be challenging to ppl new to programming as it is i think (even w/ ai)
  - ye we should break down the stuff here into concrete stuff to add to the onboarding repo (or a new repo altogether)
  - ya that might be good, we shld prob do that after as like “pre onboardings” or smth
  - ya but we also need to emphasize that we’re giving them this for learning, nd that they might not use everything in tasks (which r usually focused on niche areas). this is p standard tho even in industry but good to remind incoming 1st yrs nd so
  - true, also these shld be general enough for other projects like the NLP tool or inventory tool so shld be fine

Ideas:

- Remove the GS specific content to a degree
  - Maybe we keep the “theme” but don’t emphasize any real GS knowledge yet
- Add these features for them to complete to the current onboarding (the ones that are not already covered by the current onboarding)
- Maybe a baseline completion list, and then a 100% completion list for more advanced/niche stuff
- Ignore frontend for now
  - frontend could stay in current repo with current backend endpoint tasks fully implemented, allowing space for more frontend tasks.
- Lowk what if we do smth similar to CS136 course where they can run and execute code and check for correctness

Requirements:

- Onboarding should introduce prospecting members about the team and backend codebase architecture
- Onboarding should be able to guarantee a basic level of proficiency
- Onboarding should reflect similar file structure, organization, and architecture as GS
  - Problem solved by using a hollowed out version of GS
- Onboarding should be able to be used as a substantive project on a resume
  - To put on resume, it probably requires the completion of the advanced tasks
- Onboarding should have tiered difficulty to permit a pass threshold (standard vs advanced)
  - Proposed difference between standard and advanced: Standard will have instructions and requirements, whilst advanced will have requirements only (members are expected to design and implement their own solutions).
  - Completion of advanced should allow for priority on the team
- Onboarding should be a hollowed out version of GS, and the completion of tasks should bring the repo close to the current state of GS
  - Approx 30% of the current GS repo should be hollowed out. Majority should be standard tasks (endpoints, wrappers, etc). Few are the advanced tasks.
  - Note that the only advanced tasks currently are to reimplement the MCC auth and Commands Pipeline
  - Also note that PMs will write hints for the advanced tasks which are nuggets of information of their experience working on the task.
- Onboarding should be separated from the GS Frontend Onboarding for now
  - Mainly because frontend is incredibly scuffed and the frontend depends on backend
- Onboarding should test for precommit, mypy, and pytests that are scoped to each standard task
  - Note to not test for advanced tasks, just see the person’s implementation
  - Precommit checks should be enforced to ensure standardized code quality
- Onboarding should have a user-friendly CLI to help complete the onboarding
  - The CLI would be their ground source of truth for code correctness
  - Also CLI will have commands which aid the member
- Onboarding should use sqlite, not postgres
- Tasks:
  - Prerequisite:
    - Two Sum
    - Git clone / fork the repo
  - Standard:
    - Create endpoints using all methods of a data wrapper
    - Write a pytest file to test an existing function (run against multiple buggy implementations of the same function)
    - Recreating data wrapper extensions with a model specific method
      - Pull CORS settings with Pydantic’s <code>BaseSettings</code>
  - Advanced:
    - MCC Auth
    - Command Pipeline

<p />

<p />

<p />