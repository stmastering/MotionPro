import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
export type DevelopAdjustments = {
  exposure:number; contrast:number; highlights:number; shadows:number;
  whites:number; blacks:number; temperature:number; tint:number;
};
type Props = { file:File; alt:string; adjustments:DevelopAdjustments };
type RenderedImage = { dataUrl:string; previewWidth:number; previewHeight:number };
const clamp=(v:number)=>Math.max(0,Math.min(255,v));
const isRawFile=(name:string)=>/\.(arw|cr2|cr3|dng|nef|nrw|orf|pef|raf|raw|rw2|srw)$/i.test(name);

export default function RenderedPreview({file,alt,adjustments}:Props) {
  const canvasRef=useRef<HTMLCanvasElement>(null);
  useEffect(()=>{
    const canvas=canvasRef.current;if(!canvas)return;
    let cancelled=false;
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
          p[i]=clamp((r*exposure-128)*contrast+128+tonal+temperature-tint);
          p[i+1]=clamp((g*exposure-128)*contrast+128+tonal+tint);
          p[i+2]=clamp((b*exposure-128)*contrast+128+tonal-temperature-tint);
        }
        context.putImageData(frame,0,0);URL.revokeObjectURL(url);
      };
      image.onerror=()=>URL.revokeObjectURL(url);image.src=url;
    };
    const render=async()=>{
      try{
        const bytes=Array.from(new Uint8Array(await file.arrayBuffer()));
        const command=isRawFile(file.name)?"render_raw_preview":"render_preview";
        const result=await invoke<RenderedImage>(command,isRawFile(file.name)?{bytes}:{bytes,adjustments});
        if(cancelled)return;
        const image=new Image();image.onload=()=>draw(image,result.previewWidth,result.previewHeight);
        image.src=result.dataUrl;
      }catch(error){if(!cancelled&&!isRawFile(file.name))await fallback();else if(!cancelled)console.error("MotionPro RAW preview failed",error);}
    };
    void render();return()=>{cancelled=true;};
  },[file,adjustments]);
  return <canvas ref={canvasRef} role="img" aria-label={alt} className="rendered-preview"/>;
}
