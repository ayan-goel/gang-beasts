import {track} from '../rendering/relay/TourStage';
import type {VolumeSettings} from './volumeSettings';

// Keep the theme running across stage loads. Only the venue loop changes.
export class TourAudio {
  private readonly theme = new Audio();
  private readonly air = new Audio();
  private stage = '';
  private active = false;
  constructor(private levels:VolumeSettings) {
    this.theme.loop=this.air.loop=true;
    this.theme.preload=this.air.preload='none';
    this.theme.src=track('relay-groove')!;
  }
  setLevels(levels:VolumeSettings) {
    this.levels=levels;
    this.play(this.stage,this.active);
  }
  play(id:string, active:boolean) {
    if (id && this.stage!==id) {
      this.air.pause();
      this.air.src=track(id)!;
      this.stage=id;
    }
    this.active=active;
    const {master,music,effects,muted}=this.levels;
    this.theme.volume=master*music*.000036;
    this.air.volume=master*effects*.000035;
    for (const audio of [this.theme,this.air]) {
      if(!active || muted || document.hidden || audio.volume===0) audio.pause();
      else if(audio.paused && audio.src) void audio.play().catch(()=>{ /* A trusted key press retries autoplay. */ });
    }
  }
  stop(){this.play(this.stage,false);}
}
