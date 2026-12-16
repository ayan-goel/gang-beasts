import { SkylineSound } from '../audio/SkylineSound';
import { createRoot } from 'react-dom/client';
import { useEffect, useState } from 'react';
import { bootstrap, errorText, isCode, takenColors } from './api';
import { RoomForm } from './RoomForm';
import { RosterPanel } from './RosterPanel';
import { ArenaGallery, type Preview } from './ArenaGallery';
import './rooms.css';

function PrivateRooms() {
  const [room, setRoom] = useState<string | null>(null);
  const [requested] = useState(() => new URLSearchParams(location.search).get('code')?.toUpperCase() ?? '');
  const [preview,setPreview]=useState<Preview>(()=>requested || new URLSearchParams(location.search).has('game') ? 0 : 'classic');
  const [invite, setInvite] = useState(requested);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState('');
  const [attempt, setAttempt] = useState(0);
  useEffect(()=>{
    if (!room) return;
    // Reloading a lobby restores a seat without mounting the room form.
    const request=new AbortController();
    void takenColors(room,request.signal).then(meta=>{
      if(!request.signal.aborted)setPreview(meta.stage ?? 'classic');
    }).catch(()=>{ /* Keep the last preview if room metadata is temporarily unavailable. */ });
    return ()=>request.abort();
  },[room]);
  function enterRoom(code: string) {
    history.replaceState(null, '', '/rooms/?code=' + code);
    setInvite('');
    setRoom(code);
  }
  useEffect(() => {
    let active = true;
    setError('');
    void bootstrap().then(({room:existing, completed}) => {
      if (!active) return;
      if (requested && completed === requested && !existing) { location.replace('/'); return; }
      if (existing) {
        if (isCode(requested) && requested !== existing) setRoom(existing);
        else enterRoom(existing);
      }
      setReady(true);
    }).catch(err => { if (active) setError(errorText(err)); });
    return () => { active = false; };
  }, [attempt, requested]);
  return <main className="rooms">
    <div className="room-layout">
      <div className="room-console" key={room ?? 'admission'}>{!ready ? <section className="room-panel"><h1>Private rooms</h1>
        {error ? <><p role="alert">{error}</p><button className="room-primary" onClick={() => setAttempt(a => a + 1)}>Retry connection</button></>
          : <p role="status">Connecting to the room service…</p>}</section>
        : room ? <>
          {invite && <p role="status">You already have a seat. Leave this room to join {invite}.</p>}
          <RosterPanel code={room} onLeave={() => {
            history.replaceState(null, '', invite ? '/rooms/?code=' + invite : '/rooms/');
            setRoom(null);
          }} />
        </> : <RoomForm onPreview={setPreview} invite={invite} joinByCode={new URLSearchParams(location.search).get('action') === 'join'} onEnter={enterRoom} />}</div>
      <ArenaGallery key={preview} stage={preview} />
    </div>
  </main>;
}
createRoot(document.getElementById('app')!).render(<SkylineSound useDefaultMix><PrivateRooms /></SkylineSound>);
