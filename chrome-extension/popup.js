document.getElementById('capture').addEventListener('click', async () => {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  chrome.action.click(tab.id);
  document.getElementById('status').textContent = 'Recording...';
});

document.getElementById('stop').addEventListener('click', async () => {
  await fetch('http://localhost:8080/api/v1/capture/stop', { method: 'POST' });
  document.getElementById('status').textContent = 'Stopped';
});
