import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { listen } from '@tauri-apps/api/event';
import { save } from '@tauri-apps/api/dialog';
import { Circle, Square, Download, Trash2, Eye } from 'lucide-react';
import GuideList from './components/GuideList';
import GuideViewer from './components/GuideViewer';
import RecordingControls from './components/RecordingControls';

function App() {
  const [guides, setGuides] = useState([]);
  const [selectedGuide, setSelectedGuide] = useState(null);
  const [isRecording, setIsRecording] = useState(false);
  const [currentRecordingId, setCurrentRecordingId] = useState(null);
  const [view, setView] = useState('list'); // 'list' or 'viewer'

  useEffect(() => {
    loadGuides();

    // Listen for new steps during recording
    const unlisten = listen('new-step', (event) => {
      console.log('New step recorded:', event.payload);
      // Optionally refresh the current guide if viewing
      if (selectedGuide && selectedGuide.id === event.payload.guide_id) {
        loadGuideSteps(selectedGuide.id);
      }
    });

    // Listen for quick recording events from system tray
    const unlistenStart = listen('quick-start-recording', () => {
      handleStartRecording();
    });

    const unlistenStop = listen('quick-stop-recording', () => {
      handleStopRecording();
    });

    return () => {
      unlisten.then(fn => fn());
      unlistenStart.then(fn => fn());
      unlistenStop.then(fn => fn());
    };
  }, [selectedGuide]);

  const loadGuides = async () => {
    try {
      const allGuides = await invoke('get_guides');
      setGuides(allGuides);
    } catch (error) {
      console.error('Failed to load guides:', error);
    }
  };

  const loadGuideSteps = async (guideId) => {
    try {
      const steps = await invoke('get_guide_steps', { guideId });
      setSelectedGuide(prev => prev ? { ...prev, steps } : null);
    } catch (error) {
      console.error('Failed to load steps:', error);
    }
  };

  const handleStartRecording = async () => {
    const guideTitle = prompt('Enter a title for this guide:');
    if (!guideTitle) return;

    try {
      const guideId = await invoke('start_recording', { guideTitle });
      setIsRecording(true);
      setCurrentRecordingId(guideId);
      console.log('Recording started:', guideId);
    } catch (error) {
      console.error('Failed to start recording:', error);
      alert('Failed to start recording: ' + error);
    }
  };

  const handleStopRecording = async () => {
    try {
      await invoke('stop_recording');
      setIsRecording(false);
      setCurrentRecordingId(null);
      await loadGuides();
      console.log('Recording stopped');
    } catch (error) {
      console.error('Failed to stop recording:', error);
    }
  };

  const handleViewGuide = async (guide) => {
    try {
      const steps = await invoke('get_guide_steps', { guideId: guide.id });
      setSelectedGuide({ ...guide, steps });
      setView('viewer');
    } catch (error) {
      console.error('Failed to load guide:', error);
    }
  };

  const handleExportHTML = async (guide) => {
    try {
      const filePath = await save({
        defaultPath: `${guide.title}.html`,
        filters: [{
          name: 'HTML',
          extensions: ['html']
        }]
      });

      if (filePath) {
        await invoke('export_guide_html', {
          guideId: guide.id,
          outputPath: filePath
        });
        alert('Guide exported successfully!');
      }
    } catch (error) {
      console.error('Failed to export guide:', error);
      alert('Failed to export guide: ' + error);
    }
  };

  const handleExportPDF = async (guide) => {
    try {
      const filePath = await save({
        defaultPath: `${guide.title}.pdf`,
        filters: [{
          name: 'PDF',
          extensions: ['pdf']
        }]
      });

      if (filePath) {
        await invoke('export_guide_pdf', {
          guideId: guide.id,
          outputPath: filePath
        });
        alert('Guide exported successfully! (Note: You may need to print the HTML to PDF)');
      }
    } catch (error) {
      console.error('Failed to export guide:', error);
      alert('Failed to export guide: ' + error);
    }
  };

  const handleDeleteGuide = async (guideId) => {
    if (!confirm('Are you sure you want to delete this guide?')) return;

    try {
      await invoke('delete_guide', { guideId });
      await loadGuides();
      if (selectedGuide && selectedGuide.id === guideId) {
        setSelectedGuide(null);
        setView('list');
      }
    } catch (error) {
      console.error('Failed to delete guide:', error);
      alert('Failed to delete guide: ' + error);
    }
  };

  return (
    <div className="h-screen flex flex-col bg-gray-50">
      {/* Header */}
      <header className="bg-white shadow-sm border-b border-gray-200">
        <div className="px-6 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-4">
              <h1 className="text-2xl font-bold text-gray-900">StepRecorder</h1>
              {view === 'viewer' && (
                <button
                  onClick={() => setView('list')}
                  className="text-sm text-blue-600 hover:text-blue-700"
                >
                  ← Back to Guides
                </button>
              )}
            </div>
            <RecordingControls
              isRecording={isRecording}
              onStartRecording={handleStartRecording}
              onStopRecording={handleStopRecording}
            />
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="flex-1 overflow-hidden">
        {view === 'list' ? (
          <GuideList
            guides={guides}
            onViewGuide={handleViewGuide}
            onExportHTML={handleExportHTML}
            onExportPDF={handleExportPDF}
            onDeleteGuide={handleDeleteGuide}
          />
        ) : (
          <GuideViewer
            guide={selectedGuide}
            onBack={() => setView('list')}
            onExportHTML={handleExportHTML}
            onExportPDF={handleExportPDF}
          />
        )}
      </main>
    </div>
  );
}

export default App;
