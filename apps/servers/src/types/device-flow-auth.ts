export interface DeviceFlowAuth {
  type: "device_flow";
  clientId: string;
  deviceAuthorizationEndpoint: string;
  tokenEndpoint: string;
  scopes?: string[];
}
