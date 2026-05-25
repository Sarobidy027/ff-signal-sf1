// ============================================================
// ff-signal-sf1 — iTick WebSocket Provider
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class ITickProvider extends BaseProvider {
  constructor(config: ProviderConfig) {
    super(config, 'itick');
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      this.ws = new WebSocket(this.config.wsUrl);
      
      this.ws.on('open', () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 iTick WebSocket connected');
        
        // Souscrire aux symboles déjà enregistrés
        for (const sub of this.subscriptions) {
          this.ws?.send(JSON.stringify({
            type: 'subscribe',
            symbol: sub,
          }));
        }
        
        this.emit('connected');
        resolve();
      });
      
      this.ws.on('message', (data: WebSocket.Data) => {
        try {
          const msg = JSON.parse(data.toString());
          
          // iTick envoie des ticks/quotes
          if (msg.s && msg.ld !== undefined) {
            this.emit('tick', {
              symbol: msg.s,
              price: msg.ld,
              volume: msg.v || 0,
              direction: msg.d,
              bid: msg.b,
              ask: msg.a,
              timestamp: msg.t,
              raw: msg,
            });
          }
        } catch (err: any) {
          // Ignorer les messages non JSON
        }
      });
      
      this.ws.on('error', (error) => {
        logger.error('❌ iTick WebSocket error:', error.message);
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
    const symbolKey = stream.symbol;
    if (!this.subscriptions.has(symbolKey)) {
      this.subscriptions.add(symbolKey);
      if (this.connected && this.ws) {
        this.ws.send(JSON.stringify({
          type: 'subscribe',
          symbol: stream.symbol,
        }));
      }
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    this.subscriptions.delete(stream.symbol);
    if (this.connected && this.ws) {
      this.ws.send(JSON.stringify({
        type: 'unsubscribe',
        symbol: stream.symbol,
      }));
    }
  }
  
  close(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
  }
}