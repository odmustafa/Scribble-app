// Background service worker for StepRecorder extension
let isRecording = false;
let currentGuideId = null;
let stepCounter = 0;

// Listen for messages from content scripts
chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  console.log('[Background] Received message:', message.type);

  switch (message.type) {
    case 'CLICK_EVENT':
      handleClickEvent(message.data, sender.tab);
      break;
    
    case 'INPUT_EVENT':
      handleInputEvent(message.data, sender.tab);
      break;
    
    case 'FORM_SUBMIT':
      handleFormSubmit(message.data, sender.tab);
      break;
    
    case 'NAVIGATION':
      handleNavigation(message.data, sender.tab);
      break;
  }

  sendResponse({ received: true });
  return true;
});

// Listen for messages from popup
chrome.runtime.onConnect.addListener((port) => {
  if (port.name === 'popup') {
    port.onMessage.addListener((message) => {
      if (message.type === 'GET_STATUS') {
        port.postMessage({
          type: 'STATUS',
          isRecording,
          currentGuideId,
          stepCounter
        });
      } else if (message.type === 'START_RECORDING') {
        startRecording(message.guideId);
        port.postMessage({ type: 'RECORDING_STARTED' });
      } else if (message.type === 'STOP_RECORDING') {
        stopRecording();
        port.postMessage({ type: 'RECORDING_STOPPED' });
      }
    });
  }
});

function startRecording(guideId) {
  isRecording = true;
  currentGuideId = guideId || `guide_${Date.now()}`;
  stepCounter = 0;

  // Notify all content scripts to start recording
  chrome.tabs.query({}, (tabs) => {
    tabs.forEach((tab) => {
      chrome.tabs.sendMessage(tab.id, { type: 'START_RECORDING' }).catch(() => {
        // Tab might not have content script injected
      });
    });
  });

  console.log('[Background] Recording started');
}

function stopRecording() {
  isRecording = false;

  // Notify all content scripts to stop recording
  chrome.tabs.query({}, (tabs) => {
    tabs.forEach((tab) => {
      chrome.tabs.sendMessage(tab.id, { type: 'STOP_RECORDING' }).catch(() => {
        // Tab might not have content script injected
      });
    });
  });

  console.log('[Background] Recording stopped');
}

async function handleClickEvent(data, tab) {
  if (!isRecording) return;

  stepCounter++;

  // Capture screenshot
  const screenshot = await captureTabScreenshot(tab.id);

  // Create step data
  const step = {
    stepNumber: stepCounter,
    guideId: currentGuideId,
    actionType: 'click',
    description: generateClickDescription(data.elementInfo),
    elementInfo: data.elementInfo,
    coordinates: {
      x: data.x,
      y: data.y,
      pageX: data.pageX,
      pageY: data.pageY
    },
    screenshot,
    url: data.url,
    timestamp: data.timestamp,
    tabTitle: tab.title,
    tabUrl: tab.url
  };

  // Send to native app or store locally
  await saveStep(step);

  console.log('[Background] Click step recorded:', step.stepNumber);
}

async function handleInputEvent(data, tab) {
  if (!isRecording) return;

  stepCounter++;

  const screenshot = await captureTabScreenshot(tab.id);

  const step = {
    stepNumber: stepCounter,
    guideId: currentGuideId,
    actionType: 'input',
    description: generateInputDescription(data.elementInfo, data.value),
    elementInfo: data.elementInfo,
    value: data.value,
    screenshot,
    url: data.url,
    timestamp: data.timestamp,
    tabTitle: tab.title,
    tabUrl: tab.url
  };

  await saveStep(step);

  console.log('[Background] Input step recorded:', step.stepNumber);
}

async function handleFormSubmit(data, tab) {
  if (!isRecording) return;

  stepCounter++;

  const screenshot = await captureTabScreenshot(tab.id);

  const step = {
    stepNumber: stepCounter,
    guideId: currentGuideId,
    actionType: 'submit',
    description: 'Submitted form',
    formInfo: data.formInfo,
    formData: data.formData,
    screenshot,
    url: data.url,
    timestamp: data.timestamp,
    tabTitle: tab.title,
    tabUrl: tab.url
  };

  await saveStep(step);

  console.log('[Background] Form submit step recorded:', step.stepNumber);
}

async function handleNavigation(data, tab) {
  if (!isRecording) return;

  stepCounter++;

  const screenshot = await captureTabScreenshot(tab.id);

  const step = {
    stepNumber: stepCounter,
    guideId: currentGuideId,
    actionType: 'navigate',
    description: `Navigated to ${data.to}`,
    from: data.from,
    to: data.to,
    screenshot,
    timestamp: data.timestamp,
    tabTitle: tab.title,
    tabUrl: tab.url
  };

  await saveStep(step);

  console.log('[Background] Navigation step recorded:', step.stepNumber);
}

async function captureTabScreenshot(tabId) {
  try {
    const dataUrl = await chrome.tabs.captureVisibleTab(
      null,
      { format: 'png' }
    );
    return dataUrl;
  } catch (error) {
    console.error('[Background] Failed to capture screenshot:', error);
    return null;
  }
}

function generateClickDescription(elementInfo) {
  const tag = elementInfo.tagName;
  const text = elementInfo.text;
  
  if (tag === 'button') {
    return `Clicked button "${text}"`;
  } else if (tag === 'a') {
    return `Clicked link "${text}"`;
  } else if (tag === 'input') {
    return `Clicked ${elementInfo.type || 'input'} field`;
  } else {
    return `Clicked ${tag}${text ? ` "${text}"` : ''}`;
  }
}

function generateInputDescription(elementInfo, value) {
  const tag = elementInfo.tagName;
  const type = elementInfo.type;
  
  // Don't include actual passwords or sensitive data in description
  if (type === 'password') {
    return 'Entered password';
  } else if (type === 'email') {
    return `Entered email: ${value}`;
  } else if (tag === 'textarea') {
    return `Entered text in textarea`;
  } else {
    return `Entered "${value}" in ${type || 'input'} field`;
  }
}

async function saveStep(step) {
  // Store step in chrome.storage.local for now
  // In production, this would communicate with the native desktop app
  
  try {
    const result = await chrome.storage.local.get(['steps']);
    const steps = result.steps || [];
    steps.push(step);
    await chrome.storage.local.set({ steps });
    
    // Also send to native app if connected
    // TODO: Implement native messaging to desktop app
  } catch (error) {
    console.error('[Background] Failed to save step:', error);
  }
}

console.log('[Background] Service worker initialized');
