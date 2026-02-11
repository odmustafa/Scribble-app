import { Eye, Download, Trash2, FileText } from 'lucide-react';

function GuideList({ guides, onViewGuide, onExportHTML, onExportPDF, onDeleteGuide }) {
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

  if (guides.length === 0) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-center">
          <FileText className="w-16 h-16 text-gray-400 mx-auto mb-4" />
          <h2 className="text-xl font-semibold text-gray-700 mb-2">No guides yet</h2>
          <p className="text-gray-500">Click "Start Recording" to create your first guide</p>
        </div>
      </div>
    );
  }

  return (
    <div className="h-full overflow-y-auto p-6">
      <div className="max-w-6xl mx-auto">
        <h2 className="text-xl font-semibold text-gray-800 mb-6">Your Guides</h2>
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {guides.map((guide) => (
            <div
              key={guide.id}
              className="bg-white rounded-lg shadow-sm border border-gray-200 hover:shadow-md transition-shadow"
            >
              <div className="p-5">
                <h3 className="text-lg font-semibold text-gray-900 mb-2 truncate">
                  {guide.title}
                </h3>
                <p className="text-sm text-gray-500 mb-4">
                  Created: {formatDate(guide.created_at)}
                </p>
                
                <div className="flex items-center space-x-2">
                  <button
                    onClick={() => onViewGuide(guide)}
                    className="flex-1 flex items-center justify-center space-x-2 bg-blue-600 hover:bg-blue-700 text-white px-3 py-2 rounded-md text-sm font-medium transition-colors"
                  >
                    <Eye className="w-4 h-4" />
                    <span>View</span>
                  </button>
                  
                  <div className="relative group">
                    <button className="p-2 bg-gray-100 hover:bg-gray-200 rounded-md transition-colors">
                      <Download className="w-4 h-4 text-gray-700" />
                    </button>
                    <div className="absolute right-0 mt-2 w-48 bg-white rounded-md shadow-lg border border-gray-200 opacity-0 invisible group-hover:opacity-100 group-hover:visible transition-all z-10">
                      <button
                        onClick={() => onExportHTML(guide)}
                        className="w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-50"
                      >
                        Export as HTML
                      </button>
                      <button
                        onClick={() => onExportPDF(guide)}
                        className="w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-50"
                      >
                        Export as PDF
                      </button>
                    </div>
                  </div>
                  
                  <button
                    onClick={() => onDeleteGuide(guide.id)}
                    className="p-2 bg-red-50 hover:bg-red-100 rounded-md transition-colors"
                  >
                    <Trash2 className="w-4 h-4 text-red-600" />
                  </button>
                </div>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

export default GuideList;
