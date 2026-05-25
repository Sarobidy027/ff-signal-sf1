// ============================================================
// ff-signal-sf1 — Point d'entrée principal
// ============================================================

import { App } from './app';
import { logger } from './utils/logger';
import { loadConfig } from './core/config_loader';
import { initNativeEngine, isInitialized } from './native_bridge';

async function bootstrap(): Promise < void > {
  logger.info('🚀 ff-signal-sf1 starting...');
  
  // 1. Charger la configuration partagée
  const config = loadConfig();
  logger.info(`📋 Configuration chargée: ${config.project.name} v${config.project.version}`);
  logger.info(`📊 Symboles: ${config.symbols.forex.length + config.symbols.metals.length + config.symbols.crypto.length} paires`);
  logger.info(`⏱️  Timeframes: ${config.timeframes.all.length}`);
  logger.info(`🎯 Stratégies: ICT, VSA, OrderFlow`);
  
  // 2. Initialiser le moteur natif Rust
  const nativeOk = initNativeEngine();
  if (nativeOk) {
    logger.info('🦀 Moteur natif Rust initialisé');
  } else {
    logger.warn('⚠️  Moteur natif non disponible, fallback TypeScript');
  }
  
  // 3. Démarrer l'application
  const app = new App(config);
  await app.start();
  
  logger.info('✅ ff-signal-sf1 ready');
}

// Gestion des erreurs non catchées
process.on('uncaughtException', (error) => {
  logger.error('❌ Uncaught Exception:', error);
  process.exit(1);
});

process.on('unhandledRejection', (reason) => {
  logger.error('❌ Unhandled Rejection:', reason);
});

// Graceful shutdown
process.on('SIGTERM', async () => {
  logger.info('🛑 SIGTERM reçu, arrêt gracieux...');
  process.exit(0);
});

process.on('SIGINT', async () => {
  logger.info('🛑 SIGINT reçu, arrêt gracieux...');
  process.exit(0);
});

bootstrap().catch((error) => {
  logger.error('❌ Erreur au démarrage:', error);
  process.exit(1);
});