// ============================================================
// ff-signal-sf1 — Point d'entrée du module natif NAPI
// ============================================================

const { existsSync } = require('fs');
const { join } = require('path');

const platform = process.platform;
const arch = process.arch;

let nativeBinding = null;
let loadError = null;

function loadBinding() {
  if (nativeBinding) return nativeBinding;
  
  const candidates = [
    join(__dirname, 'ff_signal_sf1.node'),
    join(__dirname, `ff_signal_sf1-${platform}-${arch}.node`),
    join(__dirname, 'target', 'release', 'libff_signal_sf1.so'),
    join(__dirname, 'target', 'release', 'ff_signal_sf1.dll'),
    join(__dirname, 'target', 'release', 'libff_signal_sf1.dylib'),
  ];
  
  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      try {
        nativeBinding = require(candidate);
        return nativeBinding;
      } catch (e) {
        loadError = e;
      }
    }
  }
  
  throw new Error(
    `Impossible de charger le module natif ff_signal_sf1.\n` +
    `Plateforme: ${platform}-${arch}\n` +
    `Chemins essayés:\n${candidates.map(c => `  - ${c}`).join('\n')}\n` +
    `Erreur: ${loadError?.message || 'Module non trouvé'}`
  );
}

// Liaison paresseuse : chargé au premier appel
module.exports = new Proxy({}, {
  get(_, prop) {
    const binding = loadBinding();
    return binding[prop];
  },
  has(_, prop) {
    const binding = loadBinding();
    return prop in binding;
  }
});