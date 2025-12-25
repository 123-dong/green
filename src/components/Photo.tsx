import { useState, useRef, useEffect } from "preact/hooks";
import { JSX } from "preact";

export default function PhotoPicker(): JSX.Element {
  const [image, setImage] = useState<string | null>(null);
  const [cameraActive, setCameraActive] = useState(false);

  const videoRef = useRef<HTMLVideoElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const streamRef = useRef<MediaStream | null>(null);

  const stopCamera = () => {
    streamRef.current?.getTracks().forEach((t) => t.stop());
    streamRef.current = null;
    setCameraActive(false);
  };

  const openCamera = async () => {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: "user", width: 1280, height: 720 },
        audio: false,
      });
      streamRef.current = stream;
      setCameraActive(true);
    } catch {
      alert("Cannot access camera.");
    }
  };

  useEffect(() => {
    if (cameraActive && videoRef.current && streamRef.current) {
      videoRef.current.srcObject = streamRef.current;
      videoRef.current.play().catch(console.error);
    }
  }, [cameraActive]);

  const takePhoto = () => {
    const video = videoRef.current;
    if (!video || !cameraActive) return;

    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    canvas
      .getContext("2d")
      ?.drawImage(video, 0, 0, canvas.width, canvas.height);

    setImage(canvas.toDataURL("image/jpeg", 0.85));
    stopCamera();
  };

  const handleFile = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = () => setImage(reader.result as string);
    reader.readAsDataURL(file);
    stopCamera();
  };

  useEffect(() => stopCamera, []);

  return (
    <div className="flex flex-col items-center p-6 space-y-4 max-w-md mx-auto">
      <div className="flex gap-3 justify-center w-full">
        {!cameraActive ? (
          <button
            className="hidden md:block px-5 py-2.5 bg-blue-600 text-white rounded-lg shadow hover:bg-blue-700 transition"
            onClick={openCamera}
          >
            Open Camera
          </button>
        ) : (
          <button
            className="px-5 py-2.5 bg-green-600 text-white rounded-lg shadow hover:bg-green-700 transition"
            onClick={takePhoto}
          >
            Capture
          </button>
        )}

        <button
          className="px-5 py-2.5 bg-white border border-gray-300 text-gray-700 rounded-lg shadow-sm hover:bg-gray-50 transition"
          onClick={() => fileRef.current?.click()}
        >
          <span className="md:hidden">Choose / Camera</span>
          <span className="hidden md:inline">Choose File</span>
        </button>

        {cameraActive && (
          <button
            className="px-5 py-2.5 bg-red-50 text-red-600 rounded-lg hover:bg-red-100 transition"
            onClick={stopCamera}
          >
            Cancel
          </button>
        )}
      </div>

      <input
        ref={fileRef}
        type="file"
        accept="image/*"
        className="hidden"
        onChange={handleFile}
      />

      {cameraActive && (
        <div className="w-full relative rounded-2xl overflow-hidden bg-black aspect-video shadow-2xl border-4 border-white">
          <video
            ref={videoRef}
            className="w-full h-full object-cover"
            autoPlay
            playsInline
            muted
          />
        </div>
      )}

      {image && !cameraActive && (
        <div className="w-full animate-in fade-in zoom-in duration-300 relative">
          <img
            src={image}
            alt="Preview"
            className="w-full h-auto rounded-2xl shadow-lg border border-gray-200"
          />
          <button
            className="absolute -top-2 -right-2 bg-red-500 text-white w-8 h-8 rounded-full shadow-lg hover:bg-red-600 flex items-center justify-center"
            onClick={() => setImage(null)}
          >
            ✕
          </button>
        </div>
      )}
    </div>
  );
}
