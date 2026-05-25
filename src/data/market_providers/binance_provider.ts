// ============================================================
// ff-signal-sf1 — Binance WebSocket Provider
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class BinanceProvider extends BaseProvider {
  private streamBuffer: string[] = [];
  private flushInterval: NodeJS.Timeout | null = null;
  
  constructor(config: ProviderConfig) {
    super(config, 'binance');
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      const url = `${this.config.wsUrl}/stream?streams=${this.streamBuffer.join('/')}`;
      const actualUrl = this.streamBuffer.length > 0 ? url : this.config.wsUrl;
      
      this.ws = new WebSocket(actualUrl);
      
      this.ws.on('open', () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 Binance WebSocket connected');
        this.emit('connected');
        resolve();
      });
      
      this.ws.on('message', (data: WebSocket.Data) => {
        try {
          const msg = JSON.parse(data.toString());
          if (msg.stream && msg.data) {
            this.emit('kline', {
              symbol: msg.data.s || msg.stream.split('@')[0],
              timeframe: msg.data.k?.i || '1m',
              data: msg.data.k || msg.data,
              raw: msg,
            });
          }
        } catch {}
      });
      
      this.ws.on('error', (error) => {
        logger.error('❌ Binance WebSocket error:', error.message);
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
    const streamName = `${stream.symbol.toLowerCase()}@${stream.streamType === 'kline' ? `kline_${stream.timeframe || '1m'}` : 'trade'}`;
    if (!this.subscriptions.has(streamName)) {
      this.subscriptions.add(streamName);
      this.streamBuffer.push(streamName);
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    const streamName = `${stream.symbol.toLowerCase()}@${stream.streamType === 'kline' ? `kline_${stream.timeframe || '1m'}` : 'trade'}`;
    this.subscriptions.delete(streamName);
    this.streamBuffer = this.streamBuffer.filter((s) => s !== streamName);
  }
  
  close(): void {
    if (this.flushInterval) clearInterval(this.flushInterval);
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
  }
}