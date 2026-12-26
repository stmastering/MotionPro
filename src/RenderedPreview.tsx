import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";

export type DevelopAdjustments = {
  exposure:number; contrast:number; highlights:number; shadows:number;
  whites:number; blacks:number; temperature:number; tint:number;
  saturation:number; vibrance:number;
};
type Props = { file:File; alt:string; adjustments:DevelopAdjustments; onHistogram:(bins:number[])=>void; onError:(message:string|null)=>void };
type RenderedImage = { sourceWidth:number; sourceHeight:number; previewWidth:number; previewHeight:number; format:string; sessionId?:string|null };
const decodePreviewResponse=(payload:ArrayBuffer)=>{
  if(payload.byteLength<4)throw new Error("The image engine returned an incomplete preview.");
  const metadataLength=new DataView(payload).getUint32(0,true);
  if(metadataLength===0||metadataLength>payload.byteLength-4)throw new Error("The image engine returned invalid preview metadata.");
  const metadata=JSON.parse(new TextDecoder().decode(new Uint8Array(payload,4,metadataLength))) as RenderedImage;
  const png=payload.slice(4+metadataLength);
  if(png.byteLength===0)throw new Error("The image engine returned an empty preview.");
  return {metadata,url:URL.createObjectURL(new Blob([png],{type:"image/png"}))};
};
const clamp=(v:number)=>Math.max(0,Math.min(255,v));
const isRawFile=(name:string)=>/\.(arw|cr2|cr3|dng|nef|nrw|orf|pef|raf|raw|rw2|srw)$/i.test(name);
const displayPath="motionpro.image";
const syncNativeDisplayBounds=(canvas:HTMLCanvasElement)=>{
  const imageRect=canvas.getBoundingClientRect();
  const stageRect=canvas.parentElement?.parentElement?.getBoundingClientRect()??imageRect;
  const dpr=window.devicePixelRatio||1;
  return invoke<boolean>("update_embedded_display_transform",{payload:{
    path:displayPath,windowWidth:Math.max(window.innerWidth*dpr,1),windowHeight:Math.max(window.innerHeight*dpr,1),
    x:imageRect.left*dpr,y:imageRect.top*dpr,width:Math.max(imageRect.width*dpr,1),height:Math.max(imageRect.height*dpr,1),
    clipX:stageRect.left*dpr,clipY:stageRect.top*dpr,clipWidth:Math.max(stageRect.width*dpr,1),clipHeight:Math.max(stageRect.height*dpr,1),
    bgPrimary:[0.09,0.10,0.11,1],bgSecondary:[0.09,0.10,0.11,1]
  }}).catch(()=>false);
};
const hideNativeDisplay=()=>{
  const dpr=window.devicePixelRatio||1;
  return invoke<boolean>("update_embedded_display_transform",{payload:{
    path:displayPath,windowWidth:Math.max(window.innerWidth*dpr,1),windowHeight:Math.max(window.innerHeight*dpr,1),
    x:-999999,y:-999999,width:1,height:1,clipX:0,clipY:0,
    clipWidth:Math.max(window.innerWidth*dpr,1),clipHeight:Math.max(window.innerHeight*dpr,1),
    bgPrimary:[0.09,0.10,0.11,1],bgSecondary:[0.09,0.10,0.11,1]
  }}).catch(()=>false);
};

export default function RenderedPreview({file,alt,adjustments,onHistogram,onError}:Props) {
  const canvasRef=useRef<HTMLCanvasElement>(null);
  const rawSessionRef=useRef<{file:File;id:string}|null>(null);
  const sourceBytesRef=useRef<{file:File;bytes:number[]}|null>(null);
  const renderQueueRef=useRef<Promise<void>>(Promise.resolve());
  const renderGenerationRef=useRef(0);
  const nativeDisplayActiveRef=useRef(false);

  // The native surface outlives this React component; hide it when leaving Develop.
  useEffect(()=>()=>{ nativeDisplayActiveRef.current=false; void hideNativeDisplay(); },[]);
  useEffect(()=>{ if(isRawFile(file.name)){ nativeDisplayActiveRef.current=false; void hideNativeDisplay(); } },[file]);
  useEffect(()=>{
    const canvas=canvasRef.current;
    if(!canvas)return;
    const sync=()=>{ if(nativeDisplayActiveRef.current) void syncNativeDisplayBounds(canvas); };
    const observer=new ResizeObserver(sync);
    const stage=canvas.parentElement?.parentElement??canvas;
    observer.observe(stage);
    window.addEventListener("resize",sync);
    return()=>{ observer.disconnect(); window.removeEventListener("resize",sync); };
  },[]);

  useEffect(()=>{
    const canvas=canvasRef.current;if(!canvas)return;
    let cancelled=false;
    canvas.style.opacity="1";
    onError(null);
    const reportHistogram=()=>{
      const context=canvas.getContext("2d",{willReadFrequently:true});
      if(!context)return;
      const pixels=context.getImageData(0,0,canvas.width,canvas.height).data;
      const bins=Array.from({length:32},()=>0);
      for(let i=0;i<pixels.length;i+=4){
        const luminance=(0.2126*pixels[i]+0.7152*pixels[i+1]+0.0722*pixels[i+2])/255;
        bins[Math.min(31,Math.floor(luminance*32))]++;
      }
      const peak=Math.max(1,...bins);
      onHistogram(bins.map(value=>Math.max(2,Math.round(value/peak*100))));
    };
    const draw=(source:CanvasImageSource,width:number,height:number)=>{
      if(cancelled)return;
      const scale=Math.min(1,2000/Math.max(width,height));
      canvas.width=Math.max(1,Math.round(width*scale));canvas.height=Math.max(1,Math.round(height*scale));
      canvas.getContext("2d")?.drawImage(source,0,0,canvas.width,canvas.height);
    };
    const fallback=async()=>{
      const url=URL.createObjectURL(file);const image=new Image();
      image.onload=()=>{
        if(cancelled){URL.revokeObjectURL(url);return;}
        draw(image,image.naturalWidth,image.naturalHeight);
        const context=canvas.getContext("2d",{willReadFrequently:true});
        if(!context){URL.revokeObjectURL(url);return;}
        const frame=context.getImageData(0,0,canvas.width,canvas.height),p=frame.data;
        const exposure=2**adjustments.exposure;
        const contrast=(259*(adjustments.contrast+255))/(255*(259-adjustments.contrast));
        const temperature=adjustments.temperature*.55,tint=adjustments.tint*.35;
        const highlights=adjustments.highlights/100,shadows=adjustments.shadows/100;
        const whites=adjustments.whites*.42,blacks=adjustments.blacks*.42;
        for(let i=0;i<p.length;i+=4){
          const r=p[i],g=p[i+1],b=p[i+2],l=(.2126*r+.7152*g+.0722*b)/255;
          const sw=(1-l)**2,hw=l**2,tonal=shadows*sw*90+highlights*hw*90+whites*hw+blacks*sw;
          let rr=(r*exposure-128)*contrast+128+tonal+temperature-tint;
          let gg=(g*exposure-128)*contrast+128+tonal+tint;
          let bb=(b*exposure-128)*contrast+128+tonal-temperature-tint;
          const luminance=.2126*rr+.7152*gg+.0722*bb;
          const chroma=(Math.max(rr,gg,bb)-Math.min(rr,gg,bb))/255;
          const saturation=1+adjustments.saturation/100;
          const vibrance=1+(adjustments.vibrance/100)*(1-Math.min(1,chroma));
          const colorFactor=Math.max(0,saturation*vibrance);
          rr=luminance+(rr-luminance)*colorFactor;
          gg=luminance+(gg-luminance)*colorFactor;
          bb=luminance+(bb-luminance)*colorFactor;
          p[i]=clamp(rr);p[i+1]=clamp(gg);p[i+2]=clamp(bb);
        }
        context.putImageData(frame,0,0);reportHistogram();URL.revokeObjectURL(url);
      };
      image.onerror=()=>{URL.revokeObjectURL(url);if(!cancelled)onError("This image could not be decoded by the browser preview engine.");};image.src=url;
    };
    const render=async()=>{
      try{
        const raw=isRawFile(file.name);
        const existingSession=rawSessionRef.current?.file===file?rawSessionRef.current.id:null;
        let bytes: number[] | undefined;
        if(!existingSession){
          if(sourceBytesRef.current?.file===file){
            bytes=sourceBytesRef.current.bytes;
          }else{
            const loaded=Array.from(new Uint8Array(await file.arrayBuffer()));
            if(cancelled)return;
            sourceBytesRef.current={file,bytes:loaded};
            bytes=loaded;
          }
        }
        if(cancelled)return;

        // Both standard and RAW sources use RapidRAW's native WGPU surface
        // first. The RAW command reuses the decoded develop session between edits.
        try{
          const native=raw
            ? await invoke<RenderedImage>("render_raw_to_display",{bytes,sessionId:existingSession,adjustments})
            : await invoke<RenderedImage>("render_image_to_display",{bytes,adjustments});
          if(cancelled)return;
          if(raw&&native.sessionId)rawSessionRef.current={file,id:native.sessionId};
          canvas.width=Math.max(1,native.previewWidth);
          canvas.height=Math.max(1,native.previewHeight);
          nativeDisplayActiveRef.current=true;
          const updated=await syncNativeDisplayBounds(canvas);
          if(!updated)throw new Error("RapidRAW native display could not present the preview.");
          if(cancelled){nativeDisplayActiveRef.current=false;void hideNativeDisplay();return;}
          canvas.style.opacity="0";
          onHistogram([]);
          return;
        }catch(nativeError){
          if(cancelled)return;
          canvas.style.opacity="1";
          nativeDisplayActiveRef.current=false;
          await hideNativeDisplay();
          console.warn("RapidRAW native display unavailable; using IPC preview:",nativeError);
        }

        const command=raw?"render_raw_preview":"render_preview";
        const payload=await invoke<ArrayBuffer>(command,{bytes,sessionId:existingSession,adjustments});
        if(cancelled)return;
        const {metadata,url}=decodePreviewResponse(payload);
        if(raw&&metadata.sessionId)rawSessionRef.current={file,id:metadata.sessionId};
        const image=new Image();image.onload=()=>{
          URL.revokeObjectURL(url);
          if(cancelled)return;
          draw(image,metadata.previewWidth,metadata.previewHeight);
          if(!cancelled)reportHistogram();
        };
        image.onerror=()=>{
          URL.revokeObjectURL(url);
          if(!cancelled)onError("The image engine returned a preview that could not be displayed.");
        };
        image.src=url;
      }catch(error){
        if(cancelled)return;
        if(!isRawFile(file.name)){await fallback();return;}
        onError(typeof error==="string"?error:error instanceof Error?error.message:"MotionPro could not develop this RAW file.");
      }
    };
    const generation=++renderGenerationRef.current;
    renderQueueRef.current=renderQueueRef.current.catch(()=>undefined).then(async()=>{
      if(cancelled||generation!==renderGenerationRef.current)return;
      await render();
    });
    return()=>{cancelled=true;};
  },[file,adjustments,onHistogram,onError]);
  return <canvas ref={canvasRef} role="img" aria-label={alt} className="rendered-preview"/>;
}
