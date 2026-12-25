"use client";

/**
 * DEMO ONLY — This is a mock UI for illustration purposes.
 *
 * API keys shown here are not real credentials. They use clearly fake
 * "demo_key_" prefixes and are generated with crypto.randomUUID() purely
 * to populate the UI. Nothing is persisted or sent to a backend.
 *
 * In a production system:
 *   - Keys must be generated server-side with a CSPRNG and shown exactly once.
 *   - Keys must be stored as hashes (e.g. bcrypt/argon2), never in plaintext.
 *   - Use environment secrets or a secrets manager, never hard-coded values.
 */

import { useState } from "react";
import { Plus, Trash2, Copy, Check } from "lucide-react";

/** Clearly fake demo values — will not trigger secret scanners. */
const INITIAL_KEYS = [
  { id: "demo-1", name: "DEVELOPMENT_KEY", key: "demo_key_dev_xxxxxxxxxxxxxxxx", created: "2026-03-24" },
  { id: "demo-2", name: "STAGING_KEY",     key: "demo_key_stg_yyyyyyyyyyyyyyyy", created: "2026-03-01" },
];

/** Generate a placeholder demo key using the browser's CSPRNG. */
function generateDemoKey(): string {
  const random = crypto.randomUUID().replace(/-/g, "").slice(0, 24);
  return `demo_key_new_${random}`;
}

export default function ApiKeysPage() {
  const [keys, setKeys] = useState(INITIAL_KEYS);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const addKey = () => {
    const newKey = {
      id: crypto.randomUUID(),
      name: "NEW_DEMO_KEY",
      key: generateDemoKey(),
      created: new Date().toISOString().split("T")[0],
    };
    setKeys([newKey, ...keys]);
  };

  const deleteKey = (id: string) => {
    setKeys(keys.filter((k) => k.id !== id));
  };

  const copyToClipboard = (id: string, key: string) => {
    navigator.clipboard.writeText(key).catch(() => {
      // Clipboard write can fail when the page is not focused or lacks permission.
      console.warn("Clipboard write failed");
    });
    setCopiedId(id);
    setTimeout(() => setCopiedId(null), 2000);
  };

  return (
    <div style={{ maxWidth: "800px" }}>
      {/* Demo notice */}
      <div style={{
        marginBottom: "20px",
        padding: "10px 16px",
        border: "1px solid #444",
        borderRadius: "4px",
        fontSize: "0.75rem",
        color: "#aaa",
        lineHeight: "1.5",
      }}>
        <strong style={{ color: "#ffcc00" }}>DEMO MODE</strong>
        {" — "}
        These keys are placeholder values for UI demonstration only. They are not
        real credentials and are not stored anywhere. In production, keys would be
        generated server-side and shown exactly once.
      </div>

      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: "30px" }}>
        <h2 className="glow-text">API_ACCESS_KEYS</h2>
        <button onClick={addKey} style={{ display: "flex", alignItems: "center", gap: "8px" }}>
          <Plus size={16} /> GENERATE_DEMO_KEY
        </button>
      </div>

      <div className="terminal-card" style={{ padding: 0 }}>
        <div style={{
          display: "grid",
          gridTemplateColumns: "2fr 3fr 1.5fr 1fr",
          padding: "15px 20px",
          borderBottom: "1px solid #222",
          fontSize: "0.7rem",
          color: "#1d771d",
        }}>
          <div>IDENTIFIER</div>
          <div>KEY_TOKEN</div>
          <div>DATE_CREATED</div>
          <div style={{ textAlign: "right" }}>ACTIONS</div>
        </div>

        {keys.map((k) => (
          <div key={k.id} style={{
            display: "grid",
            gridTemplateColumns: "2fr 3fr 1.5fr 1fr",
            padding: "15px 20px",
            borderBottom: "1px solid #111",
            alignItems: "center",
            fontSize: "0.85rem",
          }}>
            <div style={{ fontWeight: "bold" }}>{k.name}</div>
            <div style={{ color: "#1d771d", fontFamily: "monospace" }}>{k.key}</div>
            <div style={{ fontSize: "0.7rem" }}>{k.created}</div>
            <div style={{ display: "flex", justifyContent: "flex-end", gap: "15px" }}>
              <button
                onClick={() => copyToClipboard(k.id, k.key)}
                style={{ padding: "4px", border: "none", background: "transparent" }}
                title="Copy key"
              >
                {copiedId === k.id
                  ? <Check size={16} color="#33ff33" />
                  : <Copy size={16} color="#1d771d" />}
              </button>
              <button
                onClick={() => deleteKey(k.id)}
                style={{ padding: "4px", border: "none", background: "transparent" }}
                title="Delete key"
              >
                <Trash2 size={16} color="#ff3333" />
              </button>
            </div>
          </div>
        ))}
      </div>

      <p style={{ marginTop: "20px", fontSize: "0.7rem", color: "#888", lineHeight: "1.4" }}>
        DEMO: Keys above are non-functional placeholders. Real API keys would be
        generated server-side, stored as hashes, and shown to you exactly once.
      </p>
    </div>
  );
}
