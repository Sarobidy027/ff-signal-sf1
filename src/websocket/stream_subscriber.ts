// ============================================================
// ff-signal-sf1 — Stream Subscriber (gestion des abonnements)
// ============================================================

import { ConnectionPool } from './connection_pool';
import { Config } from '../core/config_loader';
import { Instrument, loadInstruments, isWeekendInstrument } from '../data/instruments';
import { ProviderStream } from '../data/market_providers/base_provider';
import { logger } from '../utils/logger';

export class StreamSubscriber {
  private config: Config;
  private connectionPool: ConnectionPool;
  private instruments: Instrument[];
  private subscribed: Map < string, ProviderStream[] > = new Map();
  
  constructor(config: Config, connectionPool: ConnectionPool) {
    this.config = config;
    this.connectionPool = connectionPool;
    this.instruments = loadInstruments(config);
  }
  
  async subscribeAll(): Promise < void > {
    logger.info(`📡 Subscribing to ${this.instruments.length} instruments...`);
    
    for (const instrument of this.instruments) {
      await this.subscribeInstrument(instrument);
    }
    
    logger.info(`✅ Subscribed to all instruments (${this.subscribed.size} providers)`);
  }
  
  private async subscribeInstrument(instrument: Instrument): Promise < void > {
    const timeframes = this.config.timeframes.all;
    
    // --- Provider primaire ---
    const primaryProvider = this.connectionPool.getProvider(instrument.primaryProvider);
    if (primaryProvider) {
      for (const tf of timeframes) {
        const stream: ProviderStream = {
          symbol: instrument.primaryProvider === 'itick' ?
            instrument.itickSymbol || instrument.symbol :
            instrument.binanceSymbol || instrument.symbol,
          timeframe: tf,
          streamType: instrument.primaryProvider === 'itick' ? 'tick' : 'kline',
        };
        primaryProvider.subscribe(stream);
        this.addSubscription(instrument.primaryProvider, stream);
      }
    }
    
    // --- Provider secondaire (FCS API) ---
    const secondaryProvider = this.connectionPool.getProvider('fcs_api');
    if (secondaryProvider) {
      for (const tf of timeframes) {
        const stream: ProviderStream = {
          symbol: instrument.fcsSymbol,
          timeframe: this.config.timeframe_mapping.fcs_api[tf] || tf,
          streamType: 'kline',
        };
        secondaryProvider.subscribe(stream);
        this.addSubscription('fcs_api', stream);
      }
    }
  }
  
  private addSubscription(providerName: string, stream: ProviderStream): void {
    const existing = this.subscribed.get(providerName) || [];
    existing.push(stream);
    this.subscribed.set(providerName, existing);
  }
  
  async subscribeSymbol(symbol: string): Promise < void > {
    const instrument = this.instruments.find((i) => i.symbol === symbol);
    if (!instrument) {
      logger.warn(`Instrument not found: ${symbol}`);
      return;
    }
    await this.subscribeInstrument(instrument);
  }
  
  getSubscriptions(): Map < string, ProviderStream[] > {
    return new Map(this.subscribed);
  }
  
  getSubscriptionCount(): number {
    let count = 0;
    for (const streams of this.subscribed.values()) {
      count += streams.length;
    }
    return count;
  }
}