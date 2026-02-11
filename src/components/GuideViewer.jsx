import { Download } from 'lucide-react';
import { convertFileSrc } from '@tauri-apps/api/tauri';

function GuideViewer({ guide, onBack, onExportHTML, onExportPDF }) {
  if (!guide) {
    return (
      <div className="flex items-center justify-center h-full">
        <p className="text-gray-500">No guide selected</p>
      </div>
    );
  }

  const formatDate = (dateString) => {
    const date = new Date(dateString);
    return date.toLocaleDateString('en-US', {
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit'
    });
  };

  return (
    <div className="h-full overflow-y-auto bg-gray-50">
      <div className="max-w-4xl mx-auto p-6">
        {/* Guide Header */}
        <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-6 mb-6">
          <div className="flex items-start justify-between">
            <div>
              <h1 className="text-3xl font-bold text-gray-900 mb-2">{guide.title}</h1>
              <p className="text-gray-600">Created: {formatDate(guide.created_at)}</p>
              <p className="text-gray-600">Total Steps: {guide.steps?.length || 0}</p>
            </div>
            <div className="flex items-center space-x-2">
              <button
                onClick={() => onExportHTML(guide)}
                className="flex items-center space-x-2 bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded-lg font-medium transition-colors"
              >
                <Download className="w-4 h-4" />
                <span>Export HTML</span>
              </button>
              <button
                onClick={() => onExportPDF(guide)}
                className="flex items-center space-x-2 bg-green-600 hover:bg-green-700 text-white px-4 py-2 rounded-lg font-medium transition-colors"
              >
                <Download className="w-4 h-4" />
                <span>Export PDF</span>
              </button>
            </div>
          </div>
        </div>

        {/* Steps */}
        <div className="space-y-4">
          {guide.steps && guide.steps.length > 0 ? (
            guide.steps.map((step) => (
              <div
                key={step.id}
                className="bg-white rounded-lg shadow-sm border border-gray-200 p-6"
              >
                <div className="flex items-start space-x-4">
                  {/* Step Number */}
                  <div className="flex-shrink-0 w-10 h-10 bg-blue-600 text-white rounded-full flex items-center justify-center font-bold">
                    {step.step_number}
                  </div>

                  {/* Step Content */}
                  <div className="flex-1">
                    <h3 className="text-lg font-semibold text-gray-900 mb-2">
                      {step.description}
                    </h3>
                    
                    {/* Step Metadata */}
                    <div className="flex items-center space-x-4 text-sm text-gray-600 mb-4">
                      {step.app_name && (
                        <span>App: {step.app_name}</span>
                      )}
                      {step.window_title && (
                        <span>Window: {step.window_title}</span>
                      )}
                      {step.element_role && (
                        <span>Type: {step.element_role}</span>
                      )}
                    </div>

                    {/* Screenshot */}
                    {(step.annotated_path || step.screenshot_path) && (
                      <div className="rounded-lg overflow-hidden border border-gray-200 shadow-sm">
                        <img
                          src={convertFileSrc(step.annotated_path || step.screenshot_path)}
                          alt={`Step ${step.step_number} screenshot`}
                          className="w-full h-auto"
                          onError={(e) => {
                            console.error('Failed to load image:', step.annotated_path || step.screenshot_path);
                            e.target.style.display = 'none';
                          }}
                        />
                      </div>
                    )}
                  </div>
                </div>
              </div>
            ))
          ) : (
            <div className="bg-white rounded-lg shadow-sm border border-gray-200 p-8 text-center">
              <p className="text-gray-500">No steps recorded yet</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default GuideViewer;
