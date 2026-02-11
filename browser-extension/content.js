// Content script injected into all pages
(function() {
  'use strict';

  let isRecording = false;
  let lastEventTime = 0;
  const DEBOUNCE_DELAY = 200; // ms

  // Listen for messages from background script
  chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
    if (message.type === 'START_RECORDING') {
      isRecording = true;
      console.log('[StepRecorder] Recording started');
      sendResponse({ success: true });
    } else if (message.type === 'STOP_RECORDING') {
      isRecording = false;
      console.log('[StepRecorder] Recording stopped');
      sendResponse({ success: true });
    }
    return true;
  });

  // Get optimal selector for an element
  function getElementSelector(element) {
    // Priority: id > data-testid > aria-label > unique class > CSS selector
    
    // 1. Try ID (most reliable)
    if (element.id) {
      return {
        type: 'id',
        selector: `#${element.id}`,
        priority: 1
      };
    }

    // 2. Try data-testid or data-test
    const testId = element.getAttribute('data-testid') || element.getAttribute('data-test');
    if (testId) {
      return {
        type: 'data-testid',
        selector: `[data-testid="${testId}"]`,
        priority: 2
      };
    }

    // 3. Try aria-label
    const ariaLabel = element.getAttribute('aria-label');
    if (ariaLabel) {
      return {
        type: 'aria-label',
        selector: `[aria-label="${ariaLabel}"]`,
        priority: 3
      };
    }

    // 4. Try name attribute (for forms)
    const name = element.getAttribute('name');
    if (name && element.tagName.toLowerCase() === 'input') {
      return {
        type: 'name',
        selector: `input[name="${name}"]`,
        priority: 4
      };
    }

    // 5. Generate CSS selector
    const cssSelector = generateCSSSelector(element);
    return {
      type: 'css',
      selector: cssSelector,
      priority: 5
    };
  }

  function generateCSSSelector(element) {
    if (element.tagName.toLowerCase() === 'html') {
      return 'html';
    }

    const path = [];
    let current = element;

    while (current && current.nodeType === Node.ELEMENT_NODE) {
      let selector = current.tagName.toLowerCase();
      
      if (current.id) {
        selector += `#${current.id}`;
        path.unshift(selector);
        break;
      }

      if (current.className) {
        const classes = Array.from(current.classList)
          .filter(c => c && !/^[0-9]/.test(c))
          .slice(0, 2)
          .join('.');
        if (classes) {
          selector += `.${classes}`;
        }
      }

      // Add nth-child if needed for uniqueness
      const siblings = Array.from(current.parentNode?.children || []);
      const sameTagSiblings = siblings.filter(s => s.tagName === current.tagName);
      if (sameTagSiblings.length > 1) {
        const index = sameTagSiblings.indexOf(current) + 1;
        selector += `:nth-of-type(${index})`;
      }

      path.unshift(selector);
      current = current.parentElement;

      if (path.length >= 5) break; // Limit depth
    }

    return path.join(' > ');
  }

  function getElementInfo(element) {
    const info = {
      tagName: element.tagName.toLowerCase(),
      text: element.textContent?.trim().substring(0, 50) || '',
      value: element.value || '',
      type: element.type || '',
      href: element.href || '',
      src: element.src || '',
      ...getElementSelector(element)
    };

    return info;
  }

  // Track click events
  document.addEventListener('click', (event) => {
    if (!isRecording) return;

    const now = Date.now();
    if (now - lastEventTime < DEBOUNCE_DELAY) return;
    lastEventTime = now;

    const element = event.target;
    const elementInfo = getElementInfo(element);

    chrome.runtime.sendMessage({
      type: 'CLICK_EVENT',
      data: {
        elementInfo,
        x: event.clientX,
        y: event.clientY,
        pageX: event.pageX,
        pageY: event.pageY,
        url: window.location.href,
        timestamp: new Date().toISOString()
      }
    });
  }, true);

  // Track input events
  let typingTimeout;
  const typingBuffer = new Map();

  document.addEventListener('input', (event) => {
    if (!isRecording) return;

    const element = event.target;
    const elementInfo = getElementInfo(element);

    // Buffer typing to consolidate rapid keystrokes
    typingBuffer.set(element, {
      elementInfo,
      value: element.value,
      url: window.location.href
    });

    clearTimeout(typingTimeout);
    typingTimeout = setTimeout(() => {
      typingBuffer.forEach((data, el) => {
        chrome.runtime.sendMessage({
          type: 'INPUT_EVENT',
          data: {
            ...data,
            timestamp: new Date().toISOString()
          }
        });
      });
      typingBuffer.clear();
    }, 1000);
  }, true);

  // Track form submissions
  document.addEventListener('submit', (event) => {
    if (!isRecording) return;

    const form = event.target;
    const formData = new FormData(form);
    const data = {};
    
    for (let [key, value] of formData.entries()) {
      // Don't capture sensitive data
      if (!key.toLowerCase().includes('password') && 
          !key.toLowerCase().includes('ssn') &&
          !key.toLowerCase().includes('credit')) {
        data[key] = value;
      }
    }

    chrome.runtime.sendMessage({
      type: 'FORM_SUBMIT',
      data: {
        formInfo: getElementInfo(form),
        formData: data,
        url: window.location.href,
        timestamp: new Date().toISOString()
      }
    });
  }, true);

  // Track navigation
  let lastUrl = window.location.href;
  setInterval(() => {
    if (!isRecording) return;

    const currentUrl = window.location.href;
    if (currentUrl !== lastUrl) {
      chrome.runtime.sendMessage({
        type: 'NAVIGATION',
        data: {
          from: lastUrl,
          to: currentUrl,
          timestamp: new Date().toISOString()
        }
      });
      lastUrl = currentUrl;
    }
  }, 500);

  console.log('[StepRecorder] Content script loaded');
})();
