// ============================================================
// ff-signal-sf1 — FCS API WebSocket Provider
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class FCSProvider extends BaseProvider {
  private fcsClient: any = null;
  
  constructor(config: ProviderConfig) {
    super(config, 'fcs_api');
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      const key = this.config.key || '9AIcg2dzqrIsfIK0DiBSDy';
      this.ws = new WebSocket(`${this.config.wsUrl}?access_key=${key}`);
      
      this.ws.on('open', () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 FCS API WebSocket connected');
        
        // Re-souscrire aux symboles
        for (const sub of this.subscriptions) {
          const parts = sub.split(':');
          if (parts.length === 2) {
            this.ws?.send(JSON.stringify({
              type: 'subscribe',
              symbol: parts[0],
              timeframe: parts[1],
            }));
          }
        }
        
        this.emit('connected');
        resolve();
      });
      
      this.ws.on('message', (data: WebSocket.Data) => {
        try {
          const msg = JSON.parse(data.toString());
          
          if (msg.type === 'price' && msg.symbol && msg.prices) {
            this.emit('candle', {
              symbol: msg.symbol,
              prices: {
                open: msg.prices.o,
                high: msg.prices.h,
                low: msg.prices.l,
                close: msg.prices.c,
                volume: msg.prices.v,
              },
              raw: msg,
            });
          }
        } catch {}
      });
      
      this.ws.on('error', (error) => {
        logger.error('❌ FCS API WebSocket error:', error.message);
        this.emit('error', error);
        reject(error);
      });
      
      this.ws.on('close', () => {
        this.connected = false;
        this.emit('disconnected');
        this.handleReconnect();
      });
    });
  }
  
  subscribe(stream: ProviderStream): void {
    const subKey = `${stream.symbol}:${stream.timeframe || '60'}`;
    if (!this.subscriptions.has(subKey)) {
      this.subscriptions.add(subKey);
      if (this.connected && this.ws) {
        this.ws.send(JSON.stringify({
          type: 'subscribe',
          symbol: stream.symbol,
          timeframe: stream.timeframe || '60',
        }));
      }
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    const subKey = `${stream.symbol}:${stream.timeframe || '60'}`;
    this.subscriptions.delete(subKey);
  }
  
  close(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
  }
}