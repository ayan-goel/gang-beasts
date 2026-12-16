import { useEffect, useRef, useState } from 'react';

import { decodeLobbyState, type LiveRoom } from './lobbyState';
import { openRoomSocket } from './roomSocket';
import { RoomTransport, type LinkState } from './RoomTransport';
import { MatchLatency } from './MatchLatency';
import { SnapshotWatchdog } from './SnapshotWatchdog';
import { MatchFeed } from '../online/MatchFeed';
import { ContentHandshake, type LoadState, type LoadedArena } from './ContentHandshake';

export function useLiveRoom(code: string) {
  const [connection, setConnection] = useState<LiveRoom | null>(null);
  const [link, setLink] = useState<LinkState>('connected');
  const [attempt, setAttempt] = useState(0);
  const [game, setGame] = useState<(LoadedArena & {feed: MatchFeed}) | null>(null);
  const [startError, setStartError] = useState('');
  const [highLatency, setHighLatency] = useState(false);
  const [load, setLoad] = useState<LoadState>({loading: false, error: ''});
  const handshake = useRef<ContentHandshake | null>(null);
  const transport = useRef<WebSocket | null>(null);
  useEffect(() => {
    let cleanup = () => {};
    const recovery = new RoomTransport(code, open, state => {
      setLink(state);
      if (state === 'disconnected') {
        cleanup();
        setLoad({loading: false, error: ''});
        setConnection(null);
        setGame(null);
      }
    });
    setLink('connected');
    async function open() {
      cleanup();
      const pending = new AbortController();
      cleanup = () => pending.abort();
      let socket: WebSocket;
      try {
        socket = await openRoomSocket(pending.signal);
      } catch {
        if (!pending.signal.aborted) recovery.closed(false, 1006);
        return;
      }
      if (pending.signal.aborted) { socket.close(); return; }
      const content = new ContentHandshake(socket, setLoad);
      handshake.current = content;
      setLoad({loading:false, error:''});
      transport.current = socket;
      socket.binaryType = 'arraybuffer';
      setConnection(null);

      let last: LiveRoom | null = null;
      let feed: MatchFeed | null = null;
      let closed = false;
      let inMatch = false;
      let latency: MatchLatency | null = null;
      let flowControlled = false, pendingReceipt = 0;
      setHighLatency(false);
      const watchdog = new SnapshotWatchdog(() => disconnected(4008));

      function disconnected(code: number) {
        if (closed) return;
        // A half-open link can swallow the close handshake. Begin recovery as soon as silence expires.
        if (socket.readyState === WebSocket.OPEN && (code === 4002 || code === 4008)) {
          socket.close(code, code === 4002 ? 'Invalid room state' : 'Match stream stalled');
        }
        cleanup();
        setLoad({loading:false, error:''});
        setConnection(null);
        setGame(null);
        recovery.closed(inMatch, code);
      }
      setGame(null);
      setStartError('');
      socket.onopen = () => {
        socket.send(recovery.connectPacket());
      };
      socket.onmessage = event => {
        try {
          const bytes = new Uint8Array(event.data);
          if (last && !feed && bytes.length === 2 && bytes[0] === 40 && bytes[1] === 1) {
            flowControlled = true;
            return;
          }
          if (last && !feed && !latency && bytes.length === 2 && bytes[0] === 35 && bytes[1] === 1) {
            latency = new MatchLatency();
            return;
          }
          if (feed && latency && bytes[0] === 37) {
            const high = latency.reply(bytes, performance.now());
            if (high !== null) setHighLatency(high);
            return;
          }
          if (bytes[0] === 31 && !last) { recovery.acceptTicket(bytes); return; }
          if (bytes.length === 2 && bytes[0] === 33 && bytes[1] === 1 && last && !feed) {
            recovery.restored();
            return;
          }
          if (bytes.length === 2 && bytes[0] === 38 && bytes[1] === 1 && last) {
            // The server has retired every seat. Returning here cannot reconnect a finished series.
            recovery.dispose();
            cleanup();
            window.location.replace('/');
            return;
          }
          if (bytes.length === 2 && bytes[1] === 1 && bytes[0] === 28 && last && !feed) {
            // Recover a live seat even if its socket drops while the arena is still loading.
            inMatch = true;
            // Rejoining creates a cold WebGL context too. Prepare it before announcing
            // readiness so scene startup cannot starve the first snapshot receipts.
            void content.ready();
            return;
          }
          if (bytes.length === 2 && bytes[1] === 1 && bytes[0] === 27 && feed) {
            cleanup();
            setAttempt(n => n + 1);
            return;
          }
          if (last && ((!feed && (bytes[0] === 23 || bytes[0] === 26)) || (feed && bytes[0] === 34))) {
            if (!content.arena) throw new Error('Match assigned before content loaded');
            const transmit = (packet: Uint8Array) => {
              // Disposal of the old canvas can emit a final neutral input after the new assignment.
              if (feed !== assigned || socket.readyState !== WebSocket.OPEN) return;
              if (socket.bufferedAmount > 16384) { disconnected(4008); return; }
              socket.send(new Uint8Array(packet));
            };
            const assigned: MatchFeed = feed ? feed.reassign(bytes, transmit) : new MatchFeed(bytes, transmit);
            feed = assigned;
            inMatch = true;
            watchdog.progress();
            return;
          }
          if (bytes[0] === 2 && feed) {
            const entering = feed.latest === null;
            if (feed.receive(bytes) && !closed) {
              watchdog.progress();
              if (flowControlled && (++pendingReceipt >= 4 || entering)) {
                const receipt = Uint8Array.of(41,1,0,0,0,0);
                new DataView(receipt.buffer).setUint32(2,feed.latest!.tick,true);
                feed.transmit(receipt);
                pendingReceipt = 0;
              }
              if (entering && content.arena) {
                const loaded=content.arena.content;
                const shared=feed.jelly ? {...loaded,...loaded.jelly} : loaded;
                setGame({...content.arena,content:shared,feed});
              }
              const probe = latency?.probe(performance.now());
              if (probe) feed.transmit(probe);
              if (!closed) recovery.restored();
            }
            return;
          }
          if (bytes[0] === 25 && bytes.length === 3 && bytes[1] === 1) {
            setStartError(bytes[2] === 2 ? 'All match servers are busy. Try again.' : 'All players must be ready to start.');
            return;
          }
          if (bytes[0] === 21 && last) { content.acknowledge(bytes); return; }
          last = decodeLobbyState(bytes, last);
          setConnection(last);
        } catch {
          disconnected(4002);
        }
      };
      socket.onclose = event => disconnected(event.code);
      cleanup = () => {
        closed = true;
        watchdog.dispose();
        content.dispose();
        handshake.current = null;
        transport.current = null;
        socket.onopen = socket.onmessage = socket.onclose = null;
        socket.close();
      };
    }
    open();
    return () => { recovery.dispose(); cleanup(); };
  }, [code, attempt]);
  function setReady(ready: boolean) {
    if (transport.current?.readyState === WebSocket.OPEN && connection) {
      if (ready) void handshake.current?.ready();
      else {
        handshake.current?.dispose();
        transport.current.send(Uint8Array.of(18, 1, 0));
      }
    }
  }
  function start() {
    setStartError('');
    if (transport.current?.readyState === WebSocket.OPEN) transport.current.send(Uint8Array.of(22, 1));
  }
  function setWins(wins: number) {
    if (connection && connection.host === connection.slot && transport.current?.readyState === WebSocket.OPEN) {
      transport.current.send(Uint8Array.of(39, 1, wins));
    }
  }
  return {connection, disconnected: link === 'disconnected', reconnecting: link === 'recovering', game, highLatency, setWins, start, startError, load, setReady, reconnect: () => setAttempt(n => n + 1)};
}
