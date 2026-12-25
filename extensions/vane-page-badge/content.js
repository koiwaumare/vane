(() => {
  if (document.getElementById("vane-extension-badge")) return;
  const badge = document.createElement("div");
  badge.id = "vane-extension-badge";
  badge.textContent = "Loaded via Vane Chromium Extension";
  Object.assign(badge.style, {
    position: "fixed",
    right: "16px",
    bottom: "16px",
    padding: "8px 12px",
    fontFamily: "system-ui, -apple-system, sans-serif",
    fontSize: "12px",
    fontWeight: "600",
    color: "#ffffff",
    background: "#3B66D4",
    borderRadius: "6px",
    zIndex: "2147483647",
    boxShadow: "0 2px 8px rgba(0, 0, 0, 0.2)"
  });
  document.body.appendChild(badge);
})();
