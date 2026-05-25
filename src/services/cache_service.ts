// ============================================================
// ff-signal-sf1 — Cache Service (Redis)
// ============================================================

import { createRedisConnection, getRedisClient, setRedisClient } from '../core/database';
import { RedisConfig } from '../core/config_loader';
import { logger } from '../utils/logger';
import { Signal, Candle } from '../types/native_types';

export class CacheService {
  private config: RedisConfig;
  private connected: boolean = false;
  
  constructor(config: RedisConfig) {
    this.config = config;
  }
  
  async connect(): Promise < void > {
    try {
      const client = createRedisConnection(this.config);
      await client.connect();
      setRedisClient(client);
      this.connected = true;
      logger.info('🔴 Cache Redis connecté');
    } catch (error: any) {
      logger.error('❌ Erreur connexion Redis:', error.message);
      this.connected = false;
    }
  }
  
  isConnected(): boolean {
    return this.connected;
  }
  
  async get(key: string): Promise < string | null > {
    if (!this.connected) return null;
    try {
      return await getRedisClient().get(key);
    } catch {
      return null;
    }
  }
  
  async set(key: string, value: string, ttlSeconds ? : number): Promise < void > {
    if (!this.connected) return;
    try {
      if (ttlSeconds) {
        await getRedisClient().setex(key, ttlSeconds, value);
      } else {
        await getRedisClient().set(key, value);
      }
    } catch (error: any) {
      logger.warn('Cache set error:', error.message);
    }
  }
  
  async del(key: string): Promise < void > {
    if (!this.connected) return;
    try {
      await getRedisClient().del(key);
    } catch {}
  }
  
  async keys(pattern: string): Promise < string[] > {
    if (!this.connected) return [];
    try {
      return await getRedisClient().keys(pattern);
    } catch {
      return [];
    }
  }
  
  async getJSON < T > (key: string): Promise < T | null > {
    const raw = await this.get(key);
    if (!raw) return null;
    try {
      return JSON.parse(raw) as T;
    } catch {
      return null;
    }
  }
  
  async setJSON(key: string, value: any, ttlSeconds ? : number): Promise < void > {
    await this.set(key, JSON.stringify(value), ttlSeconds);
  }
  
  // --- Helpers spécifiques ---
  
  async cacheSignal(signal: Signal): Promise < void > {
    const key = `signal:${signal.id}`;
    const ttl = this.config.ttl.signals;
    await this.setJSON(key, signal, ttl);
  }
  
  async getCachedSignal(id: string): Promise < Signal | null > {
    return this.getJSON < Signal > (`signal:${id}`);
  }
  
  async cacheCandles(symbol: string, timeframe: string, candles: Candle[]): Promise < void > {
    const key = `candles:${symbol}:${timeframe}`;
    const ttl = this.config.ttl.candles;
    await this.setJSON(key, candles, ttl);
  }
  
  async getCachedCandles(symbol: string, timeframe: string): Promise < Candle[] > {
    return this.getJSON < Candle[] > (`candles:${symbol}:${timeframe}`) || [];
  }
  
  async getActiveSignals(): Promise < Signal[] > {
    const keys = await this.keys('signal:*');
    const signals: Signal[] = [];
    for (const key of keys) {
      const signal = await this.getJSON < Signal > (key.replace(`${this.config.key_prefix}:`, ''));
      if (signal && signal.expiresAt > Date.now()) {
        signals.push(signal);
      }
    }
    return signals;
  }
  
  async close(): Promise < void > {
    if (this.connected) {
      const { closeRedisConnection } = require('../core/database');
      await closeRedisConnection();
      this.connected = false;
    }
  }
}