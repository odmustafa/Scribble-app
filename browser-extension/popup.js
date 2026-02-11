// Popup script for StepRecorder extension
let port;
let isRecording = false;

// Connect to background service worker
function connectToBackground() {
  port = chrome.runtime.connect({ name: 'popup' });

  port.onMessage.addListener((message) => {
    if (message.type === 'STATUS') {
      updateUI(message.isRecording, message.stepCounter);
    } else if (message.type === 'RECORDING_STARTED') {
      isRecording = true;
      updateUI(true, 0);
    } else if (message.type === 'RECORDING_STOPPED') {
      isRecording = false;
      updateUI(false, 0);
    }
  });

  // Request current status
  port.postMessage({ type: 'GET_STATUS' });
}

function updateUI(recording, stepCount) {
  isRecording = recording;

  const statusDot = document.getElementById('statusDot');
  const statusText = document.getElementById('statusText');
  const statusInfo = document.getElementById('statusInfo');
  const actionButton = document.getElementById('actionButton');

  if (recording) {
    statusDot.className = 'dot recording';
    statusText.className = 'status-text recording';
    statusText.textContent = 'Recording';
    statusInfo.textContent = `${stepCount} step${stepCount !== 1 ? 's' : ''} recorded`;
    
    actionButton.className = 'btn-stop';
    actionButton.textContent = 'Stop Recording';
  } else {
    statusDot.className = 'dot idle';
    statusText.className = 'status-text idle';
    statusText.textContent = 'Idle';
    statusInfo.textContent = 'Not recording';
    
    actionButton.className = 'btn-start';
    actionButton.textContent = 'Start Recording';
  }
}

function handleAction() {
  if (isRecording) {
    // Stop recording
    port.postMessage({ type: 'STOP_RECORDING' });
  } else {
    // Start recording
    const guideId = `browser_guide_${Date.now()}`;
    port.postMessage({ type: 'START_RECORDING', guideId });
  }
}

// Initialize
document.addEventListener('DOMContentLoaded', () => {
  connectToBackground();

  document.getElementById('actionButton').addEventListener('click', handleAction);
});
