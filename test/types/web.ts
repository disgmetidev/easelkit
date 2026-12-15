import { createCanvas, loadImage, GlobalFonts } from '../../packages/easelkit-web';

const canvas = createCanvas(10, 10);
const bytes: Uint8Array = canvas.toBuffer('image/png');
const url: string = canvas.toDataURL();
void loadImage(bytes);
void url;
GlobalFonts.register(bytes, 'x');
// @ts-expect-error streams do not exist in the browser build
canvas.createPNGStream();
