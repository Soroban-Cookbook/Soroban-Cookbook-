"use client";

import { useDeferredValue, useEffect, useState } from "react";
import { trackSearch } from "@/lib/analytics";
import showcaseProjects from "@/data/showcase-projects.json";

type ShowcaseProject = {
  name: string;
  category: string;
  status: string;
  stack: string;
  summary: string;
  cookbookPatterns: string[];
  repo: string;
  verification: string;
};

const categories = [
  "All",
  "DeFi",
  "Infrastructure",
  "Governance",
  "Tokens",
  "Tooling",
  "Education",
];

const projects = showcaseProjects as ShowcaseProject[];

const submissionSteps = [
  "Prepare a short summary, repo URL, and evidence of which cookbook patterns you used.",
  "Pick the best-fit category and current status so the listing stays searchable.",
  "Open a pull request updating webapp/src/data/showcase-projects.json and SHOWCASE.md.",
  "If your project is not yet verified by a maintainer, mark it pending until confirmation is linked.",
];

const templates = [
  {
    name: "Starter App",
    fit: "Teams shipping their first Soroban project from one or two cookbook examples.",
  },
  {
    name: "Protocol Integration",
    fit: "Apps combining tokens, auth, cross-contract flows, or governance patterns.",
  },
  {
    name: "Developer Tooling",
    fit: "Indexers, SDK helpers, testing harnesses, analytics, and operational tooling.",
  },
];

export default function HomePage() {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("All");
  const deferredQuery = useDeferredValue(query);
  const normalizedQuery = deferredQuery.trim().toLowerCase();

  // Track search queries for documentation metrics (Issue #927).
  // The deferred value acts as a natural debounce.
  useEffect(() => {
    const trimmed = deferredQuery.trim();
    if (trimmed.length >= 3) {
      trackSearch(trimmed);
    }
  }, [deferredQuery]);

  const filteredProjects = projects.filter((project) => {
    const inCategory = category === "All" || project.category === category;
    const inSearch =
      normalizedQuery.length === 0 ||
      project.name.toLowerCase().includes(normalizedQuery) ||
      project.summary.toLowerCase().includes(normalizedQuery) ||
      project.stack.toLowerCase().includes(normalizedQuery) ||
      project.verification.toLowerCase().includes(normalizedQuery) ||
      project.repo.toLowerCase().includes(normalizedQuery) ||
      project.cookbookPatterns.some((pattern) =>
        pattern.toLowerCase().includes(normalizedQuery)
      );

    return inCategory && inSearch;
  });

  return (
    <div style={{ display: "grid", gap: "24px" }}>
      <section className="terminal-card" style={{ display: "grid", gap: "16px" }}>
        <div style={{ color: "#1d771d", fontSize: "0.8rem" }}>[ PROJECT_SHOWCASE ]</div>
        <h1 style={{ marginBottom: 0 }}>Built With The Soroban Cookbook</h1>
        <p style={{ maxWidth: "780px", lineHeight: 1.6 }}>
          A searchable catalog of public projects that reference Soroban Cookbook patterns.
          Each listing includes a source link and verification note; unverified entries are marked pending.
        </p>
      </section>

      <section
        className="terminal-card"
        style={{ display: "grid", gap: "16px", gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))" }}
      >
        <div>
          <label className="terminal-label" htmlFor="search-projects">Search Projects</label>
          <input
            id="search-projects"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="oracle, nft, streaming, tooling"
          />
        </div>
        <div>
          <label className="terminal-label" htmlFor="category-filter">Filter By Category</label>
          <select
            id="category-filter"
            value={category}
            onChange={(event) => setCategory(event.target.value)}
          >
            {categories.map((option) => (
              <option key={option} value={option}>
                {option}
              </option>
            ))}
          </select>
        </div>
        <div style={{ alignSelf: "end", color: "#1d771d", fontSize: "0.85rem" }}>
          MATCHES: {filteredProjects.length}
        </div>
      </section>

      <section
        style={{ display: "grid", gap: "20px", gridTemplateColumns: "repeat(auto-fit, minmax(280px, 1fr))" }}
      >
        {filteredProjects.map((project) => (
          <article key={project.name} className="terminal-card" style={{ display: "grid", gap: "12px" }}>
            <div style={{ display: "flex", justifyContent: "space-between", gap: "12px", flexWrap: "wrap" }}>
              <strong className="glow-text">{project.name}</strong>
              <span className="amber-text">{project.status}</span>
            </div>
            <div style={{ color: "#1d771d", fontSize: "0.85rem" }}>
              CATEGORY: {project.category} | STACK: {project.stack}
            </div>
            <p style={{ lineHeight: 1.55 }}>{project.summary}</p>
            <p style={{ lineHeight: 1.55, fontSize: "0.85rem" }}>
              <a href={project.repo} target="_blank" rel="noreferrer">Source</a>
              <span style={{ color: "#1d771d" }}> | {project.verification}</span>
            </p>
            <div style={{ display: "flex", gap: "8px", flexWrap: "wrap" }}>
              {project.cookbookPatterns.map((pattern) => (
                <span
                  key={pattern}
                  style={{ border: "1px solid #222", padding: "6px 10px", fontSize: "0.8rem" }}
                >
                  {pattern}
                </span>
              ))}
            </div>
          </article>
        ))}
      </section>

      <section
        style={{ display: "grid", gap: "20px", gridTemplateColumns: "repeat(auto-fit, minmax(320px, 1fr))" }}
      >
        <div className="terminal-card" style={{ display: "grid", gap: "12px" }}>
          <h2 style={{ marginBottom: 0 }}>Submission Process</h2>
          {submissionSteps.map((step, index) => (
            <p key={step} style={{ lineHeight: 1.55 }}>
              {index + 1}. {step}
            </p>
          ))}
        </div>

        <div className="terminal-card" style={{ display: "grid", gap: "12px" }}>
          <h2 style={{ marginBottom: 0 }}>Project Templates</h2>
          {templates.map((template) => (
            <div key={template.name} style={{ border: "1px solid #222", padding: "12px" }}>
              <div className="glow-text" style={{ marginBottom: "6px" }}>{template.name}</div>
              <p style={{ lineHeight: 1.55 }}>{template.fit}</p>
            </div>
          ))}
        </div>
      </section>

      <section className="terminal-card" style={{ display: "grid", gap: "12px" }}>
        <h2 style={{ marginBottom: 0 }}>Categories</h2>
        <div style={{ display: "flex", gap: "10px", flexWrap: "wrap" }}>
          {categories.filter((item) => item !== "All").map((item) => (
            <span key={item} style={{ border: "1px solid #222", padding: "8px 12px" }}>
              {item}
            </span>
          ))}
        </div>
      </section>
    </div>
  );
}
