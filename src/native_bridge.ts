// ============================================================
// ff-signal-sf1 — Bridge TypeScript vers le moteur natif Rust
// ============================================================

import { logger } from './utils/logger';

let nativeModule: any = null;

export function initNativeEngine(): boolean {
  try {
    nativeModule = require('../native/index.js');
    if (nativeModule && typeof nativeModule.initPipeline === 'function') {
      nativeModule.initPipeline();
      logger.info('🦀 Native engine loaded v' + nativeModule.nativeVersion());
      return true;
    }
  } catch (error) {
    logger.warn('⚠️  Native module not available, using TypeScript fallback');
    nativeModule = null;
  }
  return false;
}

export function isInitialized(): boolean {
  return nativeModule !== null && nativeModule.isInitialized();
}

export function processTick(symbol: string, timeframe: string, tickJson: string): any {
  if (nativeModule && nativeModule.processTick) {
    return nativeModule.processTick(symbol, timeframe, tickJson);
  }
  return null;
}

export function getNativeVersion(): string {
  if (nativeModule && nativeModule.nativeVersion) {
    return nativeModule.nativeVersion();
  }
  return 'fallback-ts';
}