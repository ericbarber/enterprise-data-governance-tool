const DEV_HEADERS = {
  "x-dev-subject": "local-admin",
  "x-dev-email": "admin@example.org",
  "x-dev-roles": "requester,data_owner,data_steward,security_officer,privacy_reviewer,ai_governance_reviewer,architect,builder,auditor,admin",
};

const state = {
  catalog: null,
  catalogLabels: new Map(),
  education: null,
  requests: [],
  workflowQueue: null,
  selectedId: null,
  detailTab: "summary",
  detailRenderToken: 0,
};

const elements = {
  apiDot: document.querySelector("#apiDot"),
  apiStatus: document.querySelector("#apiStatus"),
  apiDetail: document.querySelector("#apiDetail"),
  navTabs: document.querySelectorAll(".nav-tab"),
  viewPanels: document.querySelectorAll(".view-panel"),
  educationContent: document.querySelector("#educationContent"),
  intakeForm: document.querySelector("#intakeForm"),
  catalogNotice: document.querySelector("#catalogNotice"),
  classificationCatalog: document.querySelector("#classificationCatalog"),
  classificationFlags: document.querySelector("#classificationFlags"),
  evaluateButton: document.querySelector("#evaluateButton"),
  obligationPanel: document.querySelector("#obligationPanel"),
  refreshButton: document.querySelector("#refreshButton"),
  requestLookupForm: document.querySelector("#requestLookupForm"),
  requestLookupInput: document.querySelector("#requestLookupInput"),
  requestLookupStatus: document.querySelector("#requestLookupStatus"),
  workflowQueue: document.querySelector("#workflowQueue"),
  requestList: document.querySelector("#requestList"),
  requestDetail: document.querySelector("#requestDetail"),
  detailTitle: document.querySelector("#detailTitle"),
  requestCardTemplate: document.querySelector("#requestCardTemplate"),
};

const validViews = new Set(["workbench", "new-request", "education"]);

const labels = {
  ai_governance: "AI governance",
  ai_ready_dataset: "AI-ready dataset",
  ai_training_restricted: "AI training restricted",
  analytics: "Analytics",
  answer_clarification: "Answer clarification",
  approved: "Approved",
  approved_for_build: "Approved for build",
  approved_by_owner: "Approved by owner",
  architecture: "Architecture",
  architecture_review: "Architecture review",
  builder: "Builder",
  clarifications: "Clarifications",
  confidential: "Confidential",
  complete: "Complete",
  controlled_unclassified_information: "CUI",
  cmmc_level_2: "CMMC Level 2",
  credentials: "Credentials",
  criminal_justice: "Criminal justice",
  dfars_252_204_7012: "DFARS 252.204-7012",
  direct_identifier: "Direct identifiers",
  document_link: "Document link",
  control_attestation: "Control attestation",
  data_owner: "Data owner",
  data_lineage: "Data lineage",
  data_pipeline: "Data pipeline",
  data_steward: "Data steward",
  due_soon: "Due soon",
  evidence_attached: "Evidence attached",
  federal_cui_program: "Federal CUI Program",
  federal_contract_information: "FCI",
  financial_account: "Financial account",
  government_id: "Government ID",
  governance_review: "Governance review",
  health: "Health",
  archived: "Archived",
  in_delivery: "In delivery",
  internal: "Internal",
  inputs_captured: "Inputs captured",
  irs_1075: "IRS 1075",
  metric: "Metric",
  ml_model: "ML model",
  missing: "Missing",
  needs_changes: "Needs changes",
  nist_sp_800_171: "NIST SP 800-171",
  pii: "PII",
  pci_dss: "PCI DSS",
  partial: "Partial",
  precise_geolocation: "Precise geolocation",
  privacy: "Privacy",
  rejected: "Rejected",
  released: "Released",
  resolved: "Resolved",
  review_routed: "Review routed",
  review_note: "Review note",
  security: "Security",
  security_review: "Security review",
  control_verified: "Control verified",
  system_reference: "System reference",
  state_breach_notification: "State breach notification",
  state_consumer_privacy: "State consumer privacy",
  other: "Other",
  overdue: "Overdue",
  on_track: "On track",
  open: "Open",
  submitted: "Submitted",
  move_to_validation: "Move to validation",
  release_check: "Release check",
  requester: "Requester",
  resubmit: "Resubmit",
  review: "Review",
  start_delivery: "Start delivery",
  validating: "Validating",
};

function labelFor(value) {
  if (state.catalogLabels.has(value)) {
    return state.catalogLabels.get(value);
  }

  return labels[value] ?? value.replaceAll("_", " ");
}

function apiHeaders(extra = {}) {
  return {
    ...DEV_HEADERS,
    ...extra,
  };
}

function currentView() {
  const view = window.location.hash.replace(/^#\/?/, "");
  return validViews.has(view) ? view : "workbench";
}

function setView(view, updateHash = false) {
  const nextView = validViews.has(view) ? view : "workbench";

  for (const panel of elements.viewPanels) {
    panel.classList.toggle("active", panel.dataset.viewPanel === nextView);
  }

  for (const tab of elements.navTabs) {
    tab.classList.toggle("active", tab.dataset.view === nextView);
  }

  if (updateHash && currentView() !== nextView) {
    window.history.pushState(null, "", `#${nextView}`);
  }
}

async function requestJson(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    headers: apiHeaders(options.headers),
  });

  if (!response.ok) {
    const body = await response.text();
    throw new Error(body || `${response.status} ${response.statusText}`);
  }

  if (response.status === 204) {
    return null;
  }

  return response.json();
}

async function checkReady() {
  try {
    await requestJson("/readyz");
    elements.apiDot.className = "status-dot ready";
    elements.apiStatus.textContent = "API ready";
    elements.apiDetail.textContent = "PostgreSQL and migrations are available.";
  } catch (error) {
    elements.apiDot.className = "status-dot failed";
    elements.apiStatus.textContent = "API unavailable";
    elements.apiDetail.textContent = error.message;
  }
}

async function loadRequests() {
  elements.requestList.innerHTML = `<div class="message">Loading governed requests...</div>`;
  elements.workflowQueue.innerHTML = `<div class="message">Loading assignment queue...</div>`;
  const [requests, workflowQueue] = await Promise.all([
    requestJson("/api/v1/intake-requests"),
    requestJson("/api/v1/workflow/queue"),
  ]);
  state.requests = requests;
  state.workflowQueue = workflowQueue;

  if (!state.selectedId && state.requests.length > 0) {
    state.selectedId = state.requests[0].id;
  }

  renderWorkflowQueue();
  renderRequestList();
  await renderSelectedDetail();
}

async function loadWorkflowQueue() {
  state.workflowQueue = await requestJson("/api/v1/workflow/queue");
  renderWorkflowQueue();
}

async function openRequestById(rawRequestId, detailTab = "workflow") {
  const requestId = normalizeRequestId(rawRequestId);

  if (!requestId) {
    elements.requestLookupStatus.textContent = "Enter a valid request UUID.";
    return;
  }

  elements.requestLookupStatus.textContent = `Opening ${requestId}.`;

  let request = state.requests.find((item) => item.id === requestId);
  if (!request) {
    request = await requestJson(`/api/v1/intake-requests/${requestId}`);
    state.requests = [request, ...state.requests.filter((item) => item.id !== request.id)];
  }

  state.selectedId = request.id;
  state.detailTab = validDetailTab(detailTab);
  elements.requestLookupInput.value = request.id;
  elements.requestLookupStatus.textContent = `Opened ${shortId(request.id)}.`;
  setView("workbench", true);
  renderRequestList();
  await renderSelectedDetail();
}

async function loadCatalog() {
  state.catalog = await requestJson("/api/v1/classification/catalog");
  state.catalogLabels = catalogLabels(state.catalog);
  renderCatalog();
}

async function loadEducation() {
  state.education = await requestJson("/api/v1/education/content");
  renderEducation();
}

function renderEducation() {
  const content = state.education;
  elements.educationContent.innerHTML = `
    <div class="education-grid">
      <section class="education-card">
        <h3>Why these fields matter</h3>
        ${content.overview.map((item) => `<p><strong>${escapeHtml(item.title)}:</strong> ${escapeHtml(item.body)}</p>`).join("")}
      </section>
      <section class="education-card">
        <h3>CMMC Level 2</h3>
        ${renderCmmcHelp(content.cmmc_level_2_help)}
      </section>
      <section class="education-card">
        <h3>State requirements</h3>
        <p>${escapeHtml(content.state_requirement_guidance.summary)}</p>
        ${renderList("What to do", content.state_requirement_guidance.what_submitters_should_do)}
        <div class="term-stack">
          ${content.state_requirement_guidance.common_requirement_types.map(renderRequirementType).join("")}
        </div>
      </section>
    </div>
    <div class="education-grid">
      <section class="education-card education-scroll">
        <h3>Acronyms</h3>
        <div class="term-grid">
          ${content.acronyms.map(renderAcronym).join("")}
        </div>
      </section>
      <section class="education-card education-scroll">
        <h3>Classification help</h3>
        ${content.classification_help.map(renderClassificationHelp).join("")}
      </section>
      <section class="education-card education-scroll">
        <h3>Sensitive data help</h3>
        ${content.sensitive_data_help.map(renderSimpleHelp).join("")}
      </section>
    </div>
    <div class="education-grid">
      <section class="education-card education-scroll">
        <h3>Regulatory drivers</h3>
        ${content.regulatory_driver_help.map(renderSimpleHelp).join("")}
      </section>
      <section class="education-card education-scroll">
        <h3>State examples</h3>
        ${content.state_requirement_guidance.high_attention_examples.map(renderStateExample).join("")}
      </section>
      <section class="education-card education-scroll">
        <h3>Reviewer questions and sources</h3>
        ${renderList("Reviewer questions", content.state_requirement_guidance.reviewer_questions)}
        <strong>Sources</strong>
        <ul>
          ${content.sources.map((source) => `<li><a href="${escapeHtml(source.url)}" target="_blank" rel="noreferrer">${escapeHtml(source.label)}</a></li>`).join("")}
        </ul>
      </section>
    </div>
  `;
}

function renderAcronym(item) {
  return `
    <div class="term-card">
      <strong>${escapeHtml(item.term)}</strong>
      <small>${escapeHtml(item.expansion)}</small>
      <p>${escapeHtml(item.plain_language)}</p>
    </div>
  `;
}

function renderClassificationHelp(item) {
  return `
    <div class="term-card">
      <strong>${escapeHtml(item.field)}</strong>
      <p>${escapeHtml(item.plain_language)}</p>
      ${renderList("Examples", item.examples)}
      <p><strong>When to select:</strong> ${escapeHtml(item.when_to_select)}</p>
    </div>
  `;
}

function renderSimpleHelp(item) {
  const action = item.when_to_select
    ? `<p><strong>When to select:</strong> ${escapeHtml(item.when_to_select)}</p>`
    : "";
  const rationale = item.why_it_matters
    ? `<p><strong>Why it matters:</strong> ${escapeHtml(item.why_it_matters)}</p>`
    : "";

  return `
    <div class="term-card">
      <strong>${escapeHtml(item.field)}</strong>
      <p>${escapeHtml(item.plain_language)}</p>
      ${renderList("Examples", item.examples)}
      ${action}
      ${rationale}
    </div>
  `;
}

function renderCmmcHelp(help) {
  return `
    <p>${escapeHtml(help.summary)}</p>
    ${renderList("Submitter questions", help.submitter_questions)}
    ${renderList("Evidence to collect", help.evidence_to_collect)}
  `;
}

function renderRequirementType(item) {
  return `
    <div class="term-card">
      <strong>${escapeHtml(item.type)}</strong>
      <p>${escapeHtml(item.plain_language)}</p>
      <p><strong>Submitter action:</strong> ${escapeHtml(item.submitter_action)}</p>
    </div>
  `;
}

function renderStateExample(item) {
  return `
    <div class="term-card">
      <strong>${escapeHtml(item.jurisdiction)}</strong>
      <p>${escapeHtml(item.plain_language)}</p>
      <p><strong>Why it matters:</strong> ${escapeHtml(item.why_it_matters)}</p>
    </div>
  `;
}

async function evaluatePayload(payload) {
  return requestJson("/api/v1/classification/evaluate", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });
}

function catalogLabels(catalog) {
  const values = new Map();

  for (const group of Object.values(catalog.groups ?? {})) {
    if (!Array.isArray(group)) {
      continue;
    }

    for (const item of group) {
      const key = item.value ?? item.name;
      if (key && item.label) {
        values.set(key, item.label);
      }
    }
  }

  return values;
}

function renderCatalog() {
  const groups = state.catalog.groups ?? {};
  elements.catalogNotice.textContent = `Classification catalog ${state.catalog.version}; reviewed ${state.catalog.last_reviewed}. ${state.catalog.notice}`;
  elements.classificationCatalog.innerHTML = [
    renderCheckboxGroup("Data classification", "classifications", groups.classifications),
    renderCheckboxGroup("State and territory jurisdictions", "state_jurisdictions", groups.state_jurisdictions),
    renderCheckboxGroup("Regulatory drivers", "regulatory_drivers", groups.regulatory_drivers),
    renderCheckboxGroup("Sensitive data categories", "sensitive_data_types", groups.sensitive_data_types),
    renderCheckboxGroup("CUI categories", "cui_categories", groups.cui_categories),
  ].join("");
  elements.classificationFlags.innerHTML = renderBooleanFields(groups.boolean_fields);
}

function renderCheckboxGroup(legend, name, options = []) {
  return `
    <fieldset class="classification">
      <legend>${escapeHtml(legend)}</legend>
      ${options.map((option) => renderCheckbox(name, option)).join("")}
    </fieldset>
  `;
}

function renderCheckbox(name, option) {
  const checked = option.default ? "checked" : "";
  return `
    <label>
      <input type="checkbox" name="${escapeHtml(name)}" value="${escapeHtml(option.value)}" ${checked} />
      ${escapeHtml(option.label)}
    </label>
  `;
}

function renderBooleanFields(options = []) {
  return options
    .map((option) => {
      const checked = option.default ? "checked" : "";
      return `
        <label>
          <input type="checkbox" name="${escapeHtml(option.name)}" ${checked} />
          ${escapeHtml(option.label)}
        </label>
      `;
    })
    .join("");
}

function renderWorkflowQueue() {
  const queue = state.workflowQueue;

  if (!queue) {
    elements.workflowQueue.innerHTML = `<div class="message">Assignment queue unavailable.</div>`;
    return;
  }

  const items = queue.items ?? [];
  elements.workflowQueue.innerHTML = `
    <div class="queue-summary">
      ${renderQueueMetric("Total", queue.summary.total, "")}
      ${renderQueueMetric("Overdue", queue.summary.overdue, "overdue")}
      ${renderQueueMetric("Due soon", queue.summary.due_soon, "due_soon")}
    </div>
    ${
      items.length
        ? `<div class="queue-items">${items.slice(0, 6).map(renderWorkflowQueueItem).join("")}</div>`
        : `<div class="message">No active assignments for the current role set.</div>`
    }
  `;

  for (const item of elements.workflowQueue.querySelectorAll(".queue-open")) {
    item.addEventListener("click", async () => {
      try {
        await openRequestById(item.dataset.id, item.dataset.detailTab);
      } catch (error) {
        elements.requestLookupStatus.textContent = error.message;
      }
    });
  }

  for (const form of elements.workflowQueue.querySelectorAll(".assignment-form")) {
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      await submitAssignment(form.dataset.id, assignmentPayload(event.currentTarget));
    });
  }
}

function renderQueueMetric(label, value, status) {
  return `
    <div class="queue-metric ${escapeHtml(status)}">
      <span>${escapeHtml(label)}</span>
      <strong>${escapeHtml(value)}</strong>
    </div>
  `;
}

function renderWorkflowQueueItem(item) {
  const detailTab = item.queue_action === "answer_clarification" ? "clarifications" : item.queue_action === "review" ? "reviews" : "workflow";
  const review = item.pending_review ? ` - ${labelFor(item.pending_review)}` : "";
  const clarification = item.open_clarification_count
    ? ` - ${item.open_clarification_count} open clarification${item.open_clarification_count === 1 ? "" : "s"}`
    : "";
  const assignee = item.assignee_subject
    ? `Assigned to ${item.assignee_email ? `${item.assignee_subject} (${item.assignee_email})` : item.assignee_subject}`
    : "Unassigned";

  return `
    <article class="queue-item ${escapeHtml(item.sla_status)}">
      <button class="queue-open" data-id="${escapeHtml(item.request_id)}" data-detail-tab="${escapeHtml(detailTab)}" type="button">
        <span class="queue-item-topline">
          <span>${labelFor(item.queue_role)}${escapeHtml(review)}${escapeHtml(clarification)}</span>
          <strong>${labelFor(item.sla_status)}</strong>
        </span>
        <span class="queue-item-title">${escapeHtml(item.title)}</span>
        <small>Request ID ${escapeHtml(item.request_id)}</small>
        <small>${labelFor(item.queue_action)} - due ${escapeHtml(formatDate(item.due_at))} - age ${escapeHtml(item.age_hours)}h</small>
        <small>${escapeHtml(assignee)}</small>
      </button>
      <details class="assignment-box">
        <summary>${item.assignee_subject ? "Reassign owner" : "Assign owner"}</summary>
        <form class="assignment-form" data-id="${escapeHtml(item.request_id)}">
          <input type="hidden" name="queue_role" value="${escapeHtml(item.queue_role)}" />
          <input type="hidden" name="queue_action" value="${escapeHtml(item.queue_action)}" />
          <input type="hidden" name="pending_review" value="${item.pending_review ? escapeHtml(item.pending_review) : ""}" />
          <label>
            Assignee subject
            <input name="assignee_subject" required value="${item.assignee_subject ? escapeHtml(item.assignee_subject) : ""}" placeholder="entra-object-id or username" />
          </label>
          <label>
            Assignee email
            <input name="assignee_email" value="${item.assignee_email ? escapeHtml(item.assignee_email) : ""}" placeholder="person@example.org" />
          </label>
          <label>
            Note
            <input name="note" value="${item.assignment_note ? escapeHtml(item.assignment_note) : ""}" placeholder="Why this owner is accountable" />
          </label>
          <button class="review-action" type="submit">${item.assignee_subject ? "Reassign" : "Assign"}</button>
        </form>
      </details>
    </article>
  `;
}

function renderRequestList() {
  elements.requestList.innerHTML = "";

  if (state.requests.length === 0) {
    elements.requestList.innerHTML = `<div class="message">No requests yet. Submit the intake package to start the governance workflow.</div>`;
    return;
  }

  for (const request of state.requests) {
    const node = elements.requestCardTemplate.content.cloneNode(true);
    const button = node.querySelector(".request-card");
    const status = node.querySelector(".status-chip");
    const kind = node.querySelector(".kind-chip");
    const title = node.querySelector("strong");
    const summary = node.querySelector("small");

    button.dataset.id = request.id;
    button.classList.toggle("selected", request.id === state.selectedId);
    status.textContent = labelFor(request.status);
    status.classList.add(request.status);
    kind.textContent = labelFor(request.request_kind);
    title.textContent = request.title;
    summary.innerHTML = `
      ${escapeHtml(request.summary)}
      <span class="request-id-line">ID ${escapeHtml(request.id)}</span>
    `;
    button.addEventListener("click", async () => {
      try {
        await openRequestById(request.id, "summary");
      } catch (error) {
        elements.requestLookupStatus.textContent = error.message;
      }
    });

    elements.requestList.append(node);
  }
}

async function renderSelectedDetail() {
  const renderToken = ++state.detailRenderToken;
  const request = state.requests.find((item) => item.id === state.selectedId);

  if (!request) {
    elements.detailTitle.textContent = "Select a request";
    elements.requestDetail.className = "detail-empty";
    elements.requestDetail.textContent = "Choose a request from the queue to review required approvals and record decisions.";
    return;
  }

  const [reviews, transitions, clarifications, evidence, assurance, evaluation] = await Promise.all([
    requestJson(`/api/v1/intake-requests/${request.id}/reviews`),
    requestJson(`/api/v1/intake-requests/${request.id}/transitions`),
    requestJson(`/api/v1/intake-requests/${request.id}/clarifications`),
    requestJson(`/api/v1/intake-requests/${request.id}/evidence`),
    requestJson(`/api/v1/intake-requests/${request.id}/assurance`),
    evaluatePayload(request),
  ]);

  if (renderToken !== state.detailRenderToken || state.selectedId !== request.id) {
    return;
  }

  const latest = latestReviewMap(reviews);
  const reviewCount = `${approvedReviewCount(request.required_reviews, latest)}/${request.required_reviews.length}`;
  const openClarificationCount = clarifications.filter((item) => item.status === "open").length;
  const clarificationBadge = openClarificationCount
    ? `${openClarificationCount} open`
    : String(clarifications.length);
  const gapCount = assurance.gaps.length;
  const activeTab = validDetailTab(state.detailTab);
  elements.detailTitle.textContent = request.title;
  elements.requestLookupInput.value = request.id;
  elements.requestDetail.className = "detail-stack";
  elements.requestDetail.innerHTML = `
    <div class="chip-row">
      <span class="status-chip ${request.status}">${labelFor(request.status)}</span>
      ${request.classifications.map((item) => `<span class="class-chip">${labelFor(item)}</span>`).join("")}
    </div>
    <nav class="detail-tabs" aria-label="Request detail sections">
      ${renderDetailTab("summary", "Summary", "", activeTab)}
      ${renderDetailTab("workflow", "Workflow", labelFor(request.status), activeTab)}
      ${renderDetailTab("assurance", "Assurance", gapCount ? `${gapCount} gap${gapCount === 1 ? "" : "s"}` : "clear", activeTab)}
      ${renderDetailTab("evidence", "Evidence", String(evidence.length), activeTab)}
      ${renderDetailTab("obligations", "Obligations", String(evaluation.obligations.length), activeTab)}
      ${renderDetailTab("reviews", "Reviews", reviewCount, activeTab)}
      ${renderDetailTab("clarifications", "Clarifications", clarificationBadge, activeTab)}
    </nav>
    <section class="detail-section ${activeTab === "summary" ? "active" : ""}" data-detail-section="summary">
      ${renderSummary(request)}
    </section>
    <section class="detail-section ${activeTab === "workflow" ? "active" : ""}" data-detail-section="workflow">
      ${renderWorkflow(request, transitions, assurance)}
    </section>
    <section class="detail-section ${activeTab === "assurance" ? "active" : ""}" data-detail-section="assurance">
      ${renderAssurance(assurance)}
    </section>
    <section class="detail-section ${activeTab === "evidence" ? "active" : ""}" data-detail-section="evidence">
      ${renderEvidence(evidence, evaluation)}
    </section>
    <section class="detail-section ${activeTab === "obligations" ? "active" : ""}" data-detail-section="obligations">
      ${renderObligations(evaluation)}
    </section>
    <section class="detail-section ${activeTab === "reviews" ? "active" : ""}" data-detail-section="reviews">
      ${renderReviews(request, latest)}
    </section>
    <section class="detail-section ${activeTab === "clarifications" ? "active" : ""}" data-detail-section="clarifications">
      ${renderClarifications(request, clarifications, latest)}
    </section>
  `;

  for (const tab of elements.requestDetail.querySelectorAll(".detail-tab")) {
    tab.addEventListener("click", () => setDetailTab(tab.dataset.detailTab));
  }

  for (const row of elements.requestDetail.querySelectorAll(".review-row")) {
    const reviewType = row.dataset.reviewType;
    const comment = row.querySelector(".review-comment");

    for (const button of row.querySelectorAll(".review-action")) {
      button.addEventListener("click", async () => {
        await submitReview(request.id, reviewType, button.dataset.decision, comment.value);
      });
    }
  }

  const evidenceForm = elements.requestDetail.querySelector(".evidence-form");
  if (evidenceForm) {
    evidenceForm.addEventListener("submit", async (event) => {
      event.preventDefault();
      await submitEvidence(request.id, evidencePayload(event.currentTarget));
    });
  }

  const transitionForm = elements.requestDetail.querySelector(".transition-form");
  if (transitionForm) {
    transitionForm.addEventListener("submit", async (event) => {
      event.preventDefault();
      await submitTransition(request.id, transitionPayload(event.currentTarget));
    });
  }

  const clarificationForm = elements.requestDetail.querySelector(".clarification-form");
  if (clarificationForm) {
    clarificationForm.addEventListener("submit", async (event) => {
      event.preventDefault();
      await submitClarification(request.id, clarificationPayload(event.currentTarget));
    });
  }

  for (const form of elements.requestDetail.querySelectorAll(".clarification-response-form")) {
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      await submitClarificationResponse(
        request.id,
        event.currentTarget.dataset.clarificationId,
        clarificationResponsePayload(event.currentTarget),
      );
    });
  }
}

function setDetailTab(tabName) {
  state.detailTab = validDetailTab(tabName);

  for (const tab of elements.requestDetail.querySelectorAll(".detail-tab")) {
    tab.classList.toggle("active", tab.dataset.detailTab === state.detailTab);
  }

  for (const section of elements.requestDetail.querySelectorAll(".detail-section")) {
    section.classList.toggle("active", section.dataset.detailSection === state.detailTab);
  }
}

function validDetailTab(tabName) {
  const validTabs = new Set(["summary", "workflow", "assurance", "evidence", "obligations", "reviews", "clarifications"]);
  return validTabs.has(tabName) ? tabName : "summary";
}

function renderDetailTab(name, label, badge, activeTab) {
  const badgeMarkup = badge ? `<span>${escapeHtml(badge)}</span>` : "";
  return `
    <button class="detail-tab ${activeTab === name ? "active" : ""}" data-detail-tab="${escapeHtml(name)}" type="button">
      ${escapeHtml(label)}
      ${badgeMarkup}
    </button>
  `;
}

function renderWorkflow(request, transitions, assurance) {
  const options = transitionOptions(request.status, assurance);

  return `
    <div>
      <p class="eyebrow">Workflow control</p>
      <div class="workflow-layout">
        <section class="workflow-card workflow-current">
          <span>Current status</span>
          <strong>${labelFor(request.status)}</strong>
          <p>${workflowStatusHelp(request.status)}</p>
        </section>
        <section class="workflow-card">
          <strong>Move request</strong>
          ${
            options.length
              ? renderTransitionForm(options)
              : `<div class="message">No manual transition is available from this status for the current workflow policy.</div>`
          }
        </section>
      </div>
      <section class="workflow-card">
        <header>
          <strong>Status history</strong>
          <span>${transitions.length} event${transitions.length === 1 ? "" : "s"}</span>
        </header>
        ${renderTransitionHistory(transitions)}
      </section>
    </div>
  `;
}

function renderTransitionForm(options) {
  return `
    <form class="transition-form">
      <label>
        Next status
        <select name="to_status" required>
          ${options.map((option) => `<option value="${escapeHtml(option.value)}">${escapeHtml(option.label)}</option>`).join("")}
        </select>
      </label>
      <label>
        Reason
        <textarea name="reason" required placeholder="Explain the decision, constraint, or handoff reason."></textarea>
      </label>
      <button class="review-action" type="submit">Record transition</button>
      <small>${escapeHtml(options[0].description)}</small>
    </form>
  `;
}

function renderTransitionHistory(transitions) {
  if (!transitions.length) {
    return `<div class="message">No status transitions have been recorded yet.</div>`;
  }

  return `
    <div class="timeline">
      ${transitions.map(renderTransitionEvent).join("")}
    </div>
  `;
}

function renderTransitionEvent(event) {
  const from = event.from_status ? labelFor(event.from_status) : "Created";
  const mode = event.automatic ? "Automatic" : "Manual";

  return `
    <article class="timeline-item">
      <div class="timeline-marker"></div>
      <div>
        <header>
          <strong>${escapeHtml(from)} &rarr; ${escapeHtml(labelFor(event.to_status))}</strong>
          <span>${escapeHtml(mode)}</span>
        </header>
        <p>${escapeHtml(event.reason)}</p>
        <small>${escapeHtml(event.transitioned_by)} as ${escapeHtml(event.actor_role)} on ${escapeHtml(formatDate(event.created_at))}</small>
      </div>
    </article>
  `;
}

function transitionOptions(status, assurance) {
  const options = [];

  if (["governance_review", "security_review", "architecture_review"].includes(status)) {
    options.push({
      value: "rejected",
      label: "Reject request",
      description: "Use when the intake cannot proceed and should not enter build without resubmission.",
    });

    if (assurance.summary.approved_review_count === assurance.summary.required_review_count) {
      options.unshift({
        value: "approved_for_build",
        label: "Approve for build",
        description: "Allowed only after all required reviews are approved.",
      });
    }
  }

  if (status === "approved_for_build") {
    options.push({
      value: "in_delivery",
      label: "Start delivery",
      description: "Moves approved work into implementation by a builder, architect, or admin.",
    });
  }

  if (status === "in_delivery") {
    options.push({
      value: "validating",
      label: "Move to validation",
      description: "Use when implementation is ready for release checks and evidence validation.",
    });
  }

  if (status === "validating") {
    options.push({
      value: "released",
      label: "Release",
      description: "Requires approved reviews, no high-severity assurance gaps, and complete obligation evidence.",
    });
  }

  if (status === "rejected") {
    options.push({
      value: "governance_review",
      label: "Resubmit to governance review",
      description: "Use after requester or owner updates resolve the rejection reason.",
    });
    options.push({
      value: "archived",
      label: "Archive request",
      description: "Use when the rejected request is closed and should no longer be active.",
    });
  }

  if (status === "released") {
    options.push({
      value: "archived",
      label: "Archive request",
      description: "Use when the released request is no longer active but the evidence trail must be retained.",
    });
  }

  return options;
}

function workflowStatusHelp(status) {
  const help = {
    governance_review: "Ownership, privacy, AI governance, and steward reviews are being resolved before build.",
    security_review: "Security approval is required before this request can move forward.",
    architecture_review: "Architecture approval is required before build handoff.",
    approved_for_build: "Required reviews are approved. The request can be handed to delivery.",
    in_delivery: "The approved package is being implemented by the delivery team.",
    validating: "Implementation is being checked against reviews, obligations, and evidence requirements.",
    released: "The request has passed release gating and should retain its evidence package.",
    rejected: "The request needs resubmission or closure.",
    archived: "The request is retained for historical evidence and should not be changed.",
  };

  return help[status] ?? "The request is active in the governed intake workflow.";
}

function renderSummary(request) {
  return `
    <div class="meta-grid">
      <div class="meta-card"><span>Request ID</span><strong class="request-id-value">${escapeHtml(request.id)}</strong></div>
      <div class="meta-card"><span>Data owner</span><strong>${escapeHtml(request.data_owner)}</strong></div>
      <div class="meta-card"><span>Sponsor</span><strong>${escapeHtml(request.business_sponsor)}</strong></div>
      <div class="meta-card"><span>CUI</span><strong>${request.contains_cui ? "Yes" : "No"}</strong></div>
      <div class="meta-card"><span>PII</span><strong>${request.contains_pii ? "Yes" : "No"}</strong></div>
      <div class="meta-card"><span>Jurisdictions</span><strong>${profileList(request.governance_profile?.state_jurisdictions)}</strong></div>
      <div class="meta-card"><span>Drivers</span><strong>${profileList(request.governance_profile?.regulatory_drivers)}</strong></div>
    </div>
    <div class="meta-card"><span>Intended use</span><strong>${escapeHtml(request.intended_use)}</strong></div>
    <div class="meta-card"><span>Data sources</span><strong>${profileList(request.data_sources)}</strong></div>
    <div class="meta-card"><span>Sensitive data</span><strong>${profileList(request.governance_profile?.sensitive_data_types)}</strong></div>
    <div class="meta-card"><span>CUI categories</span><strong>${profileList(request.governance_profile?.cui_categories)}</strong></div>
  `;
}

function renderReviews(request, latest) {
  return `
    <div>
      <p class="eyebrow">Required reviews</p>
      <div class="review-list">
        ${request.required_reviews.map((review) => renderReviewRow(review, latest.get(review))).join("")}
      </div>
    </div>
  `;
}

function renderClarifications(request, clarifications, latest) {
  const openItems = clarifications.filter((item) => item.status === "open");

  return `
    <div>
      <p class="eyebrow">Clarification workflow</p>
      <div class="clarification-layout">
        <section class="clarification-card">
          <header>
            <strong>Open questions</strong>
            <span>${openItems.length} open</span>
          </header>
          ${
            clarifications.length
              ? `<div class="clarification-list">${clarifications.map(renderClarificationItem).join("")}</div>`
              : `<div class="message">No clarification requests have been recorded for this intake.</div>`
          }
        </section>
        <section class="clarification-card">
          <header>
            <strong>Ask for clarification</strong>
            <span>Reviewer control</span>
          </header>
          ${renderClarificationForm(request, latest)}
        </section>
      </div>
    </div>
  `;
}

function renderClarificationForm(request, latest) {
  const options = pendingReviewOptions(request, latest);

  if (!options.length) {
    return `<div class="message">No pending review scopes are available for a new clarification request.</div>`;
  }

  return `
    <form class="clarification-form">
      <label>
        Review scope
        <select name="pending_review" required>
          ${options.map((review) => `<option value="${escapeHtml(review)}">${labelFor(review)}</option>`).join("")}
        </select>
      </label>
      <label>
        Question for requester, owner, or steward
        <textarea name="question" required placeholder="Ask for the missing owner decision, data definition, jurisdiction, CUI category, approved use, or evidence link."></textarea>
      </label>
      <button class="review-action" type="submit">Open clarification</button>
      <small>Open clarifications appear in the requester queue and block forward workflow movement until answered.</small>
    </form>
  `;
}

function renderClarificationItem(item) {
  const statusClass = item.status === "open" ? "open" : "resolved";
  const response = item.response
    ? `
      <div class="clarification-response">
        <strong>Response</strong>
        <p>${escapeHtml(item.response)}</p>
        <small>${escapeHtml(item.response_by ?? "unknown")} on ${escapeHtml(formatDate(item.updated_at))}</small>
      </div>
    `
    : renderClarificationResponseForm(item);

  return `
    <article class="clarification-item ${escapeHtml(statusClass)}">
      <header>
        <div>
          <strong>${labelFor(item.queue_role)}${item.review_type ? ` - ${labelFor(item.review_type)}` : ""}</strong>
          <small>${labelFor(item.queue_action)} requested by ${escapeHtml(item.requested_by)} on ${escapeHtml(formatDate(item.created_at))}</small>
        </div>
        <span class="clarification-status ${escapeHtml(statusClass)}">${labelFor(item.status)}</span>
      </header>
      <p>${escapeHtml(item.question)}</p>
      ${response}
    </article>
  `;
}

function renderClarificationResponseForm(item) {
  return `
    <form class="clarification-response-form" data-clarification-id="${escapeHtml(item.id)}">
      <label>
        Response
        <textarea name="response" required placeholder="Provide the missing fact, decision, evidence reference, or correction."></textarea>
      </label>
      <button class="review-action" type="submit">Resolve clarification</button>
    </form>
  `;
}

function renderObligations(evaluation) {
  if (!evaluation.obligations.length) {
    return `
      <div>
        <p class="eyebrow">Obligation assessment</p>
        <div class="message">No obligation rules matched this request.</div>
      </div>
    `;
  }

  return `
    <div>
      <p class="eyebrow">Obligation assessment</p>
      <div class="obligation-stack">
        ${evaluation.obligations.map(renderObligationCard).join("")}
      </div>
    </div>
  `;
}

function renderObligationCard(obligation) {
  return `
    <article class="obligation-card">
      <header>
        <h3>${escapeHtml(obligation.title)}</h3>
        <span class="severity-chip ${escapeHtml(obligation.severity)}">${escapeHtml(obligation.severity)}</span>
      </header>
      <p>${escapeHtml(obligation.rationale)}</p>
      ${renderList("Evidence", obligation.evidence)}
      ${renderList("Mappings", obligation.control_mappings)}
      ${renderSources(obligation.sources)}
    </article>
  `;
}

function renderAssurance(assurance) {
  return `
    <div>
      <p class="eyebrow">Compliance assurance</p>
      <section class="assurance-card">
        <header>
          <div>
            <h3>${labelFor(assurance.confidence_status)}</h3>
            <p>${escapeHtml(assurance.notice)}</p>
          </div>
          <div class="assurance-score">
            <strong>${assurance.confidence_score}</strong>
            <span>confidence score</span>
          </div>
        </header>
        <div class="assurance-grid">
          <div class="meta-card"><span>Reviews approved</span><strong>${assurance.summary.approved_review_count} / ${assurance.summary.required_review_count}</strong></div>
          <div class="meta-card"><span>Obligations with evidence</span><strong>${assurance.summary.obligations_with_evidence} / ${assurance.summary.matched_obligation_count}</strong></div>
          <div class="meta-card"><span>Complete obligations</span><strong>${assurance.summary.complete_obligation_count} / ${assurance.summary.matched_obligation_count}</strong></div>
          <div class="meta-card"><span>Evidence items</span><strong>${assurance.summary.evidence_item_count}</strong></div>
          <div class="meta-card"><span>High gaps</span><strong>${assurance.summary.high_severity_gap_count}</strong></div>
          <div class="meta-card"><span>Open clarifications</span><strong>${assurance.summary.open_clarification_count ?? 0}</strong></div>
          <div class="meta-card"><span>Rule version</span><strong>${escapeHtml(assurance.matrix_version)}</strong></div>
        </div>
        <div class="assurance-columns">
          <div>
            <strong>Readiness gaps</strong>
            ${renderAssuranceGaps(assurance.gaps)}
          </div>
          <div>
            <strong>Obligation coverage</strong>
            ${renderAssuranceObligations(assurance.obligations)}
          </div>
        </div>
      </section>
    </div>
  `;
}

function renderAssuranceGaps(gaps = []) {
  if (!gaps.length) {
    return `<div class="message">No assurance gaps detected for the current mapped obligations and evidence.</div>`;
  }

  return `
    <div class="gap-list">
      ${gaps.map(renderAssuranceGap).join("")}
    </div>
  `;
}

function renderAssuranceGap(gap) {
  return `
    <article class="gap-item ${escapeHtml(gap.severity)}">
      <header>
        <strong>${escapeHtml(gap.severity)}</strong>
        ${gap.obligation_id ? `<span>${escapeHtml(gap.obligation_id)}</span>` : ""}
      </header>
      <p>${escapeHtml(gap.message)}</p>
      <small>${escapeHtml(gap.recommended_action)}</small>
    </article>
  `;
}

function renderAssuranceObligations(obligations = []) {
  if (!obligations.length) {
    return `<div class="message">No mapped obligations matched this request.</div>`;
  }

  return `
    <div class="coverage-list">
      ${obligations.map(renderAssuranceObligation).join("")}
    </div>
  `;
}

function renderAssuranceObligation(obligation) {
  return `
    <article class="coverage-item">
      <header>
        <strong>${escapeHtml(obligation.title)}</strong>
        <span class="coverage-chip ${escapeHtml(obligation.status)}">${labelFor(obligation.status)}</span>
      </header>
      <small>${escapeHtml(obligation.mapped_evidence_count)} / ${escapeHtml(obligation.required_evidence_count)} mapped evidence items</small>
    </article>
  `;
}

function renderList(label, values = []) {
  if (!values.length) {
    return "";
  }

  return `
    <strong>${escapeHtml(label)}</strong>
    <ul>${values.map((value) => `<li>${escapeHtml(value)}</li>`).join("")}</ul>
  `;
}

function renderSources(sources = []) {
  if (!sources.length) {
    return "";
  }

  return `
    <strong>Sources</strong>
    <ul>${sources.map(renderSource).join("")}</ul>
  `;
}

function renderSource(source) {
  if (source.startsWith("http")) {
    return `<li><a href="${escapeHtml(source)}" target="_blank" rel="noreferrer">${escapeHtml(source)}</a></li>`;
  }

  return `<li>${escapeHtml(source)}</li>`;
}

function renderEvidence(evidence, evaluation) {
  const suggestions = [
    ...new Set(
      evaluation.obligations.flatMap((obligation) =>
        obligation.evidence.map((item) => `${obligation.id}: ${item}`),
      ),
    ),
  ];

  return `
    <div>
      <p class="eyebrow">Evidence package</p>
      <div class="evidence-layout">
        <section class="evidence-card">
          <header>
            <strong>Captured evidence</strong>
            <span>${evidence.length} item${evidence.length === 1 ? "" : "s"}</span>
          </header>
          ${
            evidence.length
              ? `<div class="evidence-list">${evidence.map(renderEvidenceItem).join("")}</div>`
              : `<div class="message">No evidence captured yet. Add contract references, architecture notes, control attestations, data lineage, or approved links before build release.</div>`
          }
        </section>
        <form class="evidence-card evidence-form">
          <header>
            <strong>Add evidence</strong>
            <span>Mapped to this request</span>
          </header>
          <label>
            Evidence type
            <select name="evidence_type" required>
              <option value="document_link">Document link</option>
              <option value="system_reference">System reference</option>
              <option value="control_attestation">Control attestation</option>
              <option value="data_lineage">Data lineage</option>
              <option value="review_note">Review note</option>
              <option value="other">Other</option>
            </select>
          </label>
          <label>
            Obligation
            <select name="obligation_id">
              <option value="">General request evidence</option>
              ${evaluation.obligations.map((obligation) => `<option value="${escapeHtml(obligation.id)}">${escapeHtml(obligation.title)}</option>`).join("")}
            </select>
          </label>
          <label>
            Title
            <input name="title" required placeholder="System boundary diagram" />
          </label>
          <label>
            Control mapping
            <input name="control_mapping" placeholder="CMMC Level 2 / NIST SP 800-171 AC family" />
          </label>
          <label>
            Link or reference
            <input name="uri" placeholder="https://wiki.example/evidence or ticket ID" />
          </label>
          <label>
            Description
            <textarea name="description" placeholder="Explain what this evidence proves and who owns it."></textarea>
          </label>
          <button class="review-action" type="submit">Add evidence</button>
        </form>
        <section class="evidence-card">
          <header>
            <strong>Suggested evidence</strong>
            <span>From matched obligations</span>
          </header>
          ${suggestions.length ? renderList("Collect or link", suggestions) : `<div class="message">No obligation-specific evidence suggestions matched.</div>`}
        </section>
      </div>
    </div>
  `;
}

function renderEvidenceItem(item) {
  const mapping = [item.obligation_id, item.control_mapping].filter(Boolean).join(" / ");
  const uri = item.uri
    ? `<a href="${escapeHtml(item.uri)}" target="_blank" rel="noreferrer">${escapeHtml(item.uri)}</a>`
    : "";
  const description = item.description ? `<p>${escapeHtml(item.description)}</p>` : "";

  return `
    <article class="evidence-item">
      <header>
        <strong>${escapeHtml(item.title)}</strong>
        <span>${labelFor(item.evidence_type)}</span>
      </header>
      ${mapping ? `<small>${escapeHtml(mapping)}</small>` : ""}
      ${description}
      ${uri}
      <footer>Submitted by ${escapeHtml(item.submitted_by)} on ${escapeHtml(formatDate(item.created_at))}</footer>
    </article>
  `;
}

function renderReviewRow(reviewType, latest) {
  const decision = latest?.decision ?? "pending";
  const reviewer = latest ? ` by ${escapeHtml(latest.reviewer_subject)}` : "";
  const comment = latest?.comment ? `<small>${escapeHtml(latest.comment)}</small>` : "";

  return `
    <div class="review-row" data-review-type="${reviewType}">
      <header>
        <strong>${labelFor(reviewType)}</strong>
        <span class="review-chip">${labelFor(decision)}${reviewer}</span>
      </header>
      ${comment}
      <textarea class="review-comment" placeholder="Reviewer comment or required constraints"></textarea>
      <div class="review-actions">
        <button class="review-action" data-decision="approved" type="button">Approve</button>
        <button class="review-action needs_changes" data-decision="needs_changes" type="button">Needs changes</button>
        <button class="review-action rejected" data-decision="rejected" type="button">Reject</button>
      </div>
    </div>
  `;
}

function latestReviewMap(reviews) {
  const latest = new Map();

  for (const review of reviews) {
    if (!latest.has(review.review_type)) {
      latest.set(review.review_type, review);
    }
  }

  return latest;
}

function approvedReviewCount(requiredReviews, latest) {
  return requiredReviews.filter((review) => latest.get(review)?.decision === "approved").length;
}

function pendingReviewOptions(request, latest) {
  return request.required_reviews.filter((review) => latest.get(review)?.decision !== "approved");
}

function reviewQueueRole(reviewType) {
  const roles = {
    ai_governance: "ai_governance_reviewer",
    architecture: "architect",
    data_owner: "data_owner",
    data_steward: "data_steward",
    privacy: "privacy_reviewer",
    security: "security_officer",
  };

  return roles[reviewType] ?? "admin";
}

async function submitReview(intakeRequestId, reviewType, decision, comment) {
  const request = await requestJson(`/api/v1/intake-requests/${intakeRequestId}/reviews`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify({
      review_type: reviewType,
      decision,
      comment: comment?.trim() || null,
    }),
  });

  state.requests = state.requests.map((item) => (item.id === request.id ? request : item));
  await loadWorkflowQueue();
  renderRequestList();
  await renderSelectedDetail();
}

async function submitEvidence(intakeRequestId, payload) {
  await requestJson(`/api/v1/intake-requests/${intakeRequestId}/evidence`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  await loadWorkflowQueue();
  await renderSelectedDetail();
}

async function submitTransition(intakeRequestId, payload) {
  const request = await requestJson(`/api/v1/intake-requests/${intakeRequestId}/transitions`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  state.requests = state.requests.map((item) => (item.id === request.id ? request : item));
  state.detailTab = "workflow";
  await loadWorkflowQueue();
  renderRequestList();
  await renderSelectedDetail();
}

async function submitClarification(intakeRequestId, payload) {
  await requestJson(`/api/v1/intake-requests/${intakeRequestId}/clarifications`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  state.detailTab = "clarifications";
  await loadWorkflowQueue();
  await renderSelectedDetail();
}

async function submitClarificationResponse(intakeRequestId, clarificationId, payload) {
  await requestJson(`/api/v1/intake-requests/${intakeRequestId}/clarifications/${clarificationId}/response`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  state.detailTab = "clarifications";
  await loadWorkflowQueue();
  await renderSelectedDetail();
}

async function submitAssignment(intakeRequestId, payload) {
  await requestJson(`/api/v1/intake-requests/${intakeRequestId}/assignments`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  await loadWorkflowQueue();
  if (state.selectedId === intakeRequestId) {
    await renderSelectedDetail();
  }
}

function evidencePayload(form) {
  const data = new FormData(form);

  return {
    evidence_type: String(data.get("evidence_type")),
    title: String(data.get("title")).trim(),
    description: nullIfBlank(data.get("description")),
    uri: nullIfBlank(data.get("uri")),
    obligation_id: nullIfBlank(data.get("obligation_id")),
    control_mapping: nullIfBlank(data.get("control_mapping")),
  };
}

function assignmentPayload(form) {
  const data = new FormData(form);
  const pendingReview = nullIfBlank(data.get("pending_review"));

  return {
    queue_role: String(data.get("queue_role")),
    queue_action: String(data.get("queue_action")),
    pending_review: pendingReview,
    assignee_subject: String(data.get("assignee_subject")).trim(),
    assignee_email: nullIfBlank(data.get("assignee_email")),
    note: nullIfBlank(data.get("note")),
  };
}

function clarificationPayload(form) {
  const data = new FormData(form);
  const pendingReview = String(data.get("pending_review"));

  return {
    queue_role: reviewQueueRole(pendingReview),
    queue_action: "review",
    pending_review: pendingReview,
    question: String(data.get("question")).trim(),
  };
}

function clarificationResponsePayload(form) {
  const data = new FormData(form);

  return {
    response: String(data.get("response")).trim(),
  };
}

function transitionPayload(form) {
  const data = new FormData(form);

  return {
    to_status: String(data.get("to_status")),
    reason: String(data.get("reason")).trim(),
  };
}

function formPayload(form) {
  const data = new FormData(form);
  const classifications = data.getAll("classifications");
  const stateJurisdictions = data.getAll("state_jurisdictions");
  const regulatoryDrivers = data.getAll("regulatory_drivers");
  const sensitiveDataTypes = data.getAll("sensitive_data_types");
  const cuiCategories = [
    ...data.getAll("cui_categories"),
    ...splitList(data.get("additional_cui_categories")),
  ];
  const dataSources = String(data.get("data_sources"))
    .split(/[\n,]/)
    .map((source) => source.trim())
    .filter(Boolean);

  return {
    title: String(data.get("title")).trim(),
    summary: String(data.get("summary")).trim(),
    request_kind: String(data.get("request_kind")),
    business_sponsor: String(data.get("business_sponsor")).trim(),
    data_owner: String(data.get("data_owner")).trim(),
    data_sources: dataSources,
    intended_use: String(data.get("intended_use")).trim(),
    classifications,
    contains_cui: data.get("contains_cui") === "on",
    contains_pii: data.get("contains_pii") === "on",
    ai_training_approved: data.get("ai_training_approved") === "on",
    governance_profile: {
      state_jurisdictions: stateJurisdictions,
      regulatory_drivers: regulatoryDrivers,
      sensitive_data_types: sensitiveDataTypes,
      cui_categories: cuiCategories,
      cui_specified: data.get("cui_specified") === "on",
      retention_requirement: nullIfBlank(data.get("retention_requirement")),
      data_residency_requirement: nullIfBlank(data.get("data_residency_requirement")),
      operational_constraints: {
        external_sharing: data.get("external_sharing") === "on",
        cross_border_transfer: data.get("cross_border_transfer") === "on",
        legal_hold: data.get("legal_hold") === "on",
      },
    },
  };
}

function profileList(values = []) {
  if (!values.length) {
    return "Not specified";
  }

  return values.map(labelFor).join(", ");
}

function nullIfBlank(value) {
  const trimmed = String(value ?? "").trim();
  return trimmed ? trimmed : null;
}

function normalizeRequestId(value) {
  const requestId = String(value ?? "").trim().toLowerCase();
  const uuidPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
  return uuidPattern.test(requestId) ? requestId : null;
}

function shortId(value) {
  return String(value).slice(0, 8);
}

function splitList(value) {
  return String(value ?? "")
    .split(/[\n,]/)
    .map((item) => item.trim())
    .filter(Boolean);
}

function formatDate(value) {
  return new Date(value).toLocaleString();
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

elements.intakeForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const payload = formPayload(event.currentTarget);
  const request = await requestJson("/api/v1/intake-requests", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });

  state.requests = [request, ...state.requests];
  state.selectedId = request.id;
  state.detailTab = "summary";
  await loadWorkflowQueue();
  setView("workbench", true);
  renderRequestList();
  await renderSelectedDetail();
});

elements.refreshButton.addEventListener("click", loadRequests);
elements.requestLookupForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const data = new FormData(event.currentTarget);

  try {
    await openRequestById(data.get("request_id"));
  } catch (error) {
    elements.requestLookupStatus.textContent = error.message;
  }
});
elements.evaluateButton.addEventListener("click", async () => {
  elements.obligationPanel.innerHTML = "Evaluating obligation rules.";
  try {
    const evaluation = await evaluatePayload(formPayload(elements.intakeForm));
    elements.obligationPanel.innerHTML = renderObligations(evaluation);
  } catch (error) {
    elements.obligationPanel.innerHTML = `<div class="message">${escapeHtml(error.message)}</div>`;
  }
});

for (const tab of elements.navTabs) {
  tab.addEventListener("click", () => setView(tab.dataset.view, true));
}

window.addEventListener("hashchange", () => setView(currentView()));

async function boot() {
  setView(currentView());
  await loadCatalog();
  await loadEducation();
  await checkReady();
  await loadRequests();

  const params = new URLSearchParams(window.location.search);
  const requestId = params.get("request_id") ?? params.get("request");
  if (requestId) {
    await openRequestById(requestId, params.get("tab") ?? "workflow");
  }
}

boot().catch((error) => {
  elements.apiDot.className = "status-dot failed";
  elements.apiStatus.textContent = "UI startup failed";
  elements.apiDetail.textContent = error.message;
  elements.requestList.innerHTML = `<div class="message">${escapeHtml(error.message)}</div>`;
});
