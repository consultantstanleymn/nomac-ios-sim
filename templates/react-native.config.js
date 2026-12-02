// Simulator build only. The Google ML Kit prebuilt objects crash ld64.lld on Linux,
// and the simulator has no camera. After editing, run: x86sim dev pod ios install
module.exports = {
  dependencies: {
    "@react-native-ml-kit/barcode-scanning": { platforms: { ios: null } },
    "@react-native-ml-kit/text-recognition": { platforms: { ios: null } },
  },
};
