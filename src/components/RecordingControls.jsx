import { Circle, Square } from 'lucide-react';

function RecordingControls({ isRecording, onStartRecording, onStopRecording }) {
  return (
    <div className="flex items-center space-x-3">
      {!isRecording ? (
        <button
          onClick={onStartRecording}
          className="flex items-center space-x-2 bg-red-600 hover:bg-red-700 text-white px-4 py-2 rounded-lg font-medium transition-colors"
        >
          <Circle className="w-5 h-5" />
          <span>Start Recording</span>
        </button>
      ) : (
        <div className="flex items-center space-x-3">
          <div className="flex items-center space-x-2 bg-red-100 text-red-700 px-4 py-2 rounded-lg">
            <div className="w-3 h-3 bg-red-600 rounded-full animate-pulse" />
            <span className="font-medium">Recording...</span>
          </div>
          <button
            onClick={onStopRecording}
            className="flex items-center space-x-2 bg-gray-800 hover:bg-gray-900 text-white px-4 py-2 rounded-lg font-medium transition-colors"
          >
            <Square className="w-5 h-5" />
            <span>Stop</span>
          </button>
        </div>
      )}
    </div>
  );
}

export default RecordingControls;
