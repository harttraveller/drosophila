// Simulate: one fly, running now. Not built yet; the screen says so.

export function Simulate() {
  return (
    <div className="screen">
      <div className="panel">
        <div className="empty">
          <div style={{ maxWidth: 520 }}>
            <div className="label" style={{ marginBottom: 10 }}>
              Simulate
            </div>
            <div style={{ fontSize: 14, color: "var(--text-2)" }}>
              One fly running live, with tools to change its world and its brain, is the next part
              of the app to be built. Experiments, and playing back the flies of an experiment side
              by side, are under <b style={{ color: "var(--text)" }}>Experiment</b>.
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
