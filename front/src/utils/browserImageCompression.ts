import imageCompression from 'browser-image-compression'

export const compressImage = async (file: File) => {
  const compressed = await imageCompression(file, {
    maxSizeMB: 3,
    maxWidthOrHeight: 1920,
    useWebWorker: true,
  })
  return new File([compressed], file.name, {
    type: file.type,
    lastModified: Date.now(),
  })
}
