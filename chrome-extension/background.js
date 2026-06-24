chrome.action.onClicked.addListener(async (tab) => {
  try {
    const streamId = await chrome.tabCapture.getMediaStreamId({
      targetTabId: tab.id
    });

    // Send to Showreel server
    const response = await fetch('http://localhost:8080/api/v1/capture/extension', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        streamId,
        url: tab.url,
        title: tab.title
      })
    });

    if (response.ok) {
      chrome.action.setBadgeText({ text: 'REC', tabId: tab.id });
      chrome.action.setBadgeBackgroundColor({ color: '#FF0000' });
    }
  } catch (err) {
    console.error('Capture failed:', err);
  }
});
