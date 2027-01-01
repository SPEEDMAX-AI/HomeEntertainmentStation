const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('relayDesktop', {
  mainHandlesMenu: true,
  toggleWindow: () => ipcRenderer.send('relay:toggle-window'),
  focusWindow: () => ipcRenderer.send('relay:focus-window'),
  handleMenuPress: () => ipcRenderer.send('relay:menu-press'),
  toggleNativeFullscreen: () => ipcRenderer.send('relay:toggle-fullscreen'),
  isNativeFullscreen: () => ipcRenderer.invoke('relay:is-fullscreen'),
  onNativeFullscreenChange: (callback) => {
    const listener = (_event, value) => callback(Boolean(value));
    ipcRenderer.on('relay:fullscreen-state', listener);
    return () => ipcRenderer.removeListener('relay:fullscreen-state', listener);
  },
});

// IPTV bridge: a fixed list of invoke channels only. No generic ipcRenderer,
// fs, child_process or arbitrary network access is exposed to the renderer.
contextBridge.exposeInMainWorld('iptv', {
  listPlaylists: () => ipcRenderer.invoke('iptv:playlists:list'),
  addPlaylist: (playlist) => ipcRenderer.invoke('iptv:playlists:add', playlist),
  updatePlaylist: (id, patch) => ipcRenderer.invoke('iptv:playlists:update', id, patch),
  refreshPlaylist: (id) => ipcRenderer.invoke('iptv:playlists:refresh', id),
  removePlaylist: (id) => ipcRenderer.invoke('iptv:playlists:remove', id),
  listGroups: (playlistId) => ipcRenderer.invoke('iptv:groups:list', playlistId),
  listChannels: (query) => ipcRenderer.invoke('iptv:channels:list', query),
  setFavorite: (channelId, fav) => ipcRenderer.invoke('iptv:channels:favorite', channelId, fav),
  setHidden: (channelId, hidden) => ipcRenderer.invoke('iptv:channels:hidden', channelId, hidden),
  getNowNext: (playlistId, channelId) => ipcRenderer.invoke('iptv:epg:nowNext', playlistId, channelId),
  getNowNextBatch: (playlistId, channelIds) => ipcRenderer.invoke('iptv:epg:nowNextBatch', playlistId, channelIds),
  refreshEpg: (playlistId) => ipcRenderer.invoke('iptv:epg:refresh', playlistId),
  getSettings: () => ipcRenderer.invoke('iptv:settings:get'),
  setSettings: (patch) => ipcRenderer.invoke('iptv:settings:set', patch),
});
