async function drawRadar() {
  const data = await fetch("assets/radar.json");
  const jsonData = await data.json();
  radar_visualization({
    svg_id: "radar",
    width: 1450,
    height: 1000,
    scale: 1,
    colors: {
      background: "#f3f4f6",
      grid: "#111827",
      inactive: "#ddd",
    },
    // title: "Personal Tech Radar",
    quadrants: [
      { name: "Languages and Web" },
      { name: "Databases and Messaging" },
      { name: "Data, ML and AI" },
      { name: "Platform and Cloud" },
    ],
    rings: [
      { name: "Adopt", color: "#a855f7" },
      { name: "Trial", color: "#6366f1" },
      { name: "Assess", color: "#ec4899" },
      { name: "Hold", color: "#0ea5e9" },
    ],
    print_layout: true,
    links_in_new_tabs: true,
    entries: jsonData.entries,
  });
}

document.addEventListener("DOMContentLoaded", () => {
  drawRadar();
});
