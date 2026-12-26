# 原版主窗口功能入口与窗体清单

基线 Wireshark v5.0.1，源码静态声明。动作可能按状态、平台或插件启用；运行时验证仍待完成。

主窗口 270 个 QAction 声明；全局 621 个 Designer 动作。菜单与工具栏共享动作时会重复列出。

## mainToolBar

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Open | actionFileOpen | Ctrl+O |
| Start | actionCaptureStart | Ctrl+E |
| Stop | actionCaptureStop | Ctrl+E |
| Close | actionFileClose | Ctrl+W |
| Next Packet | actionGoNextPacket | Ctrl+Down |
| Previous Packet | actionGoPreviousPacket | Ctrl+Up |
| First Packet | actionGoFirstPacket | Ctrl+Home |
| Last Packet | actionGoLastPacket | Ctrl+End |
| Go to Packet… | actionGoGoToPacket | Ctrl+G |
| Save | actionFileSave | Ctrl+S |
| Reload | actionViewReload | Ctrl+R |
| Options… | actionCaptureOptions | Ctrl+K |
| Restart | actionCaptureRestart | Ctrl+R |
| Find Packet… | actionEditFindPacket | Ctrl+F |
| Colorize Packet List | actionViewColorizePacketList | — |
| Zoom In | actionViewZoomIn | Ctrl++ |
| Zoom Out | actionViewZoomOut | Ctrl+- |
| Normal Size | actionViewNormalSize | Ctrl+0 |
| Reset Layout | actionViewResetLayout | Ctrl+Shift+W |
| Resize Columns | actionViewResizeColumns | Ctrl+Shift+R |
| Auto Scroll in Live Capture | actionGoAutoScroll | — |
| Aggregate Packets | actionAggregationView | — |

## menuBar > File

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Open | actionFileOpen | Ctrl+O |
| Quit | actionFileQuit | Ctrl+Q |
| Close | actionFileClose | Ctrl+W |
| Merge… | actionFileMerge | — |
| Import from Hex Dump… | actionFileImportFromHexDump | — |
| Save | actionFileSave | Ctrl+S |
| Save As… | actionFileSaveAs | Ctrl+Shift+S |
| Export Specified Packets… | actionFileExportPackets | — |
| Export Packet Bytes… | actionFileExportPacketBytes | Ctrl+Shift+X |
| Export TLS Session Keys… | actionFileExportTLSSessionKeys | — |
| Print… | actionFilePrint | Ctrl+P |
| Export PDUs to File… | actionFileExportPDU | — |
| Strip Headers… | actionFileStripHeaders | — |

## menuBar > Capture

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Start | actionCaptureStart | Ctrl+E |
| Stop | actionCaptureStop | Ctrl+E |
| Options… | actionCaptureOptions | Ctrl+K |
| Capture Filters… | actionCaptureCaptureFilters | — |
| Refresh Interfaces | actionCaptureRefreshInterfaces | F5 |
| Restart | actionCaptureRestart | Ctrl+R |

## menuBar > File > Open Recent

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| No files found | actionDummyNoFilesFound | — |

## menuBar > Help

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| User's Guide | actionHelpContents | F1 |
| Website | actionHelpWebsite | — |
| FAQs | actionHelpFAQ | — |
| Downloads | actionHelpDownloads | — |
| Wiki | actionHelpWiki | — |
| Sample Captures | actionHelpSampleCaptures | — |
| About Wireshark | actionHelpAbout | — |
| Discord | actionHelpDiscord | — |
| Release Notes | actionHelpReleaseNotes | — |
| Check for Updates… | actionHelpCheckUpdates | — |

## menuBar > Help > Manual pages

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Wireshark | actionHelpMPWireshark | — |
| Display Filters | actionHelpMPWireshark_Filter | — |
| Display Filter Reference | actionHelpMPWireshark_FilterReference | — |
| TShark | actionHelpMPTShark | — |
| Rawshark | actionHelpMPRawshark | — |
| Dumpcap | actionHelpMPDumpcap | — |
| Mergecap | actionHelpMPMergecap | — |
| Editcap | actionHelpMPEditcap | — |
| Text2pcap | actionHelpMPText2pcap | — |
| Capinfos | actionHelpMPCapinfos | — |
| Reordercap | actionHelpMPReordercap | — |

## menuBar > Go

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Next Packet | actionGoNextPacket | Ctrl+Down |
| Previous Packet | actionGoPreviousPacket | Ctrl+Up |
| Next Packet in Conversation | actionGoNextConversationPacket | Ctrl+. |
| Previous Packet in Conversation | actionGoPreviousConversationPacket | Ctrl+, |
| Next Packet In History | actionGoNextHistoryPacket | Alt+Right |
| Previous Packet In History | actionGoPreviousHistoryPacket | Alt+Left |
| First Packet | actionGoFirstPacket | Ctrl+Home |
| Last Packet | actionGoLastPacket | Ctrl+End |
| First Packet in Conversation | actionGoFirstConversationPacket | — |
| Last Packet in Conversation | actionGoLastConversationPacket | — |
| Go to Packet… | actionGoGoToPacket | Ctrl+G |
| Auto Scroll in Live Capture | actionGoAutoScroll | — |
| Go to Linked Packet | actionGoGoToLinkedPacket | — |

## menuBar > View

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Expand Subtrees | actionViewExpandSubtrees | Shift+Right |
| Collapse Subtrees | actionViewCollapseSubtrees | Shift+Left |
| Expand All | actionViewExpandAll | Ctrl+Right |
| Collapse All | actionViewCollapseAll | Ctrl+Left |
| Redissect Packets | actionViewRedissect | — |
| Reload | actionViewReload | Ctrl+R |
| Reload as File Format/Capture | actionViewReload_as_File_Format_or_Capture | Ctrl+Shift+F |
| Main Toolbar | actionViewMainToolbar | — |
| Filter Toolbar | actionViewFilterToolbar | — |
| Colorize Packet List | actionViewColorizePacketList | — |
| Pin Selected Rows | actionViewPinSelectedRows | — |
| Unpin All Rows | actionViewUnpinAllRows | — |
| Reset Layout | actionViewResetLayout | Ctrl+Shift+W |
| Resize Columns | actionViewResizeColumns | Ctrl+Shift+R |
| Wireless Toolbar | actionViewWirelessToolbar | — |
| Status Bar | actionViewStatusBar | — |
| Packet List | actionViewPacketList | — |
| Packet Details | actionViewPacketDetails | — |
| Packet Bytes | actionViewPacketBytes | — |
| Packet Diagram | actionViewPacketDiagram | — |
| Coloring Rules… | actionViewColoringRules | — |
| Tagging Rules… | actionViewTaggingRules | — |
| Show Packet in New Window | actionViewShowPacketInNewWindow | — |
| Aggregate Packets | actionAggregationView | — |
| Full Screen | actionViewFullScreen | — |

## menuBar > File > File Set

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| List Files | actionFileSetListFiles | — |
| Next File | actionFileSetNextFile | — |
| Previous File | actionFileSetPreviousFile | — |

## menuBar > File > Export Packet Dissections

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| As Plain Text… | actionFileExportAsPlainText | — |
| As CSV… | actionFileExportAsCSV | — |
| As "C" Arrays… | actionFileExportAsCArrays | — |
| As PSML XML… | actionFileExportAsPSML | — |
| As PDML XML… | actionFileExportAsPDML | — |
| As JSON… | actionFileExportAsJSON | — |

## menuBar > Edit > Copy

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Description | actionEditCopyDescription | Ctrl+Alt+Shift+D |
| As Plain Text | actionCopyListAsText | — |
| As CSV | actionCopyListAsCSV | — |
| As YAML | actionCopyListAsYAML | — |
| As HTML | actionCopyListAsHTML | — |
| All Visible Items | actionCopyAllVisibleItems | Ctrl+Alt+Shift+A |
| All Visible Selected Tree Items | actionCopyAllVisibleSelectedTreeItems | — |
| Field Name | actionEditCopyFieldName | Ctrl+Alt+Shift+F |
| Value | actionEditCopyValue | Ctrl+Alt+Shift+V |
| As Filter | actionEditCopyAsFilter | Ctrl+Shift+C |

## menuBar > Analyze

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Display Filters… | actionAnalyzeDisplayFilters | — |
| Display Filter Macros… | actionAnalyzeDisplayFilterMacros | — |
| Apply as Column | actionAnalyzeApplyAsColumn | Ctrl+Shift+I |
| Decode As… | actionAnalyzeDecodeAs | Ctrl+Shift+U |
| Reload Lua Plugins | actionAnalyzeReloadLuaPlugins | Ctrl+Shift+L |
| Expert Information | actionAnalyzeExpertInfo | — |
| Display Filter Expression… | actionDisplayFilterExpression | — |
| Enabled Protocols… | actionAnalyzeEnabledProtocols | Ctrl+Shift+E |
| Show Packet Bytes… | actionAnalyzeShowPacketBytes | Ctrl+Shift+O |

## menuBar > Edit

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Find Packet… | actionEditFindPacket | Ctrl+F |
| Find Next | actionEditFindNext | Ctrl+N |
| Find Previous | actionEditFindPrevious | Ctrl+B |
| Mark/Unmark Selected | actionEditMarkSelected | Ctrl+M |
| Mark All Displayed | actionEditMarkAllDisplayed | Ctrl+Shift+M |
| Unmark All Displayed | actionEditUnmarkAllDisplayed | Ctrl+Alt+M |
| Next Mark | actionEditNextMark | Ctrl+Shift+N |
| Previous Mark | actionEditPreviousMark | Ctrl+Shift+B |
| Ignore/Unignore Selected | actionEditIgnoreSelected | Ctrl+D |
| Ignore All Displayed | actionEditIgnoreAllDisplayed | Ctrl+Shift+D |
| Unignore All Displayed | actionEditUnignoreAllDisplayed | Ctrl+Alt+D |
| Set/Unset Time Reference | actionEditSetTimeReference | Ctrl+T |
| Unset All Time References | actionEditUnsetAllTimeReferences | Ctrl+Alt+T |
| Next Time Reference | actionEditNextTimeReference | Ctrl+Alt+N |
| Previous Time Reference | actionEditPreviousTimeReference | Ctrl+Alt+B |
| Time Shift… | actionEditTimeShift | Ctrl+Shift+T |
| Delete All Packet Comments | actionDeleteAllPacketComments | — |
| Inject TLS Secrets | actionEditInjectTLSSecrets | — |
| Inject ESP Secrets | actionEditInjectESPSecrets | — |
| Discard All Secrets | actionEditDiscardAllSecrets | — |
| Configuration Profiles… | actionEditConfigurationProfiles | Ctrl+Shift+A |
| Preferences… | actionEditPreferences | Ctrl+Shift+P |

## menuBar > Statistics

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Capture File Properties | actionStatisticsCaptureFileProperties | Ctrl+Alt+Shift+C |
| Protocol Hierarchy | actionStatisticsProtocolHierarchy | — |
| Flow Graph | actionStatisticsFlowGraph | — |
| ANCP | actionStatisticsANCP | — |
| Collectd | actionStatisticsCollectd | — |
| Distribution | actionStatisticsDistribution | — |
| HART-IP | actionStatisticsHART_IP | — |
| HPFEEDS | actionStatisticsHpfeeds | — |
| HTTP2 | actionStatisticsHTTP2 | — |
| Packet Lengths | actionStatisticsPacketLengths | — |
| Sametime | actionStatisticsSametime | — |
| I/O Graphs | actionStatisticsIOGraph | — |
| Plots | actionStatisticsPlot | — |
| Conversations | actionStatisticsConversations | — |
| Endpoints | actionStatisticsEndpoints | — |
| REGISTER_STAT_GROUP_UNSORTED | actionStatistics_REGISTER_STAT_GROUP_UNSORTED | — |
| REGISTER_STAT_GROUP_RSERPOOL | actionStatistics_REGISTER_STAT_GROUP_RSERPOOL | — |
| Resolved Addresses | actionStatisticsResolvedAddresses | — |
| UDP Multicast Streams | actionStatisticsUdpMulticastStreams | — |

## menuBar > Statistics > TCP Stream Graphs

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Time Sequence (Stevens) | actionStatisticsTcpStreamStevens | — |
| Throughput | actionStatisticsTcpStreamThroughput | — |
| Round Trip Time | actionStatisticsTcpStreamRoundTripTime | — |
| Window Scaling | actionStatisticsTcpStreamWindowScaling | — |
| Time Sequence (tcptrace) | actionStatisticsTcpStreamTcptrace | — |
| Duplication Table | actionStatisticsTcpStreamDedupTable | — |

## menuBar > Analyze > SCTP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Analyse this Association | actionSCTPAnalyseThisAssociation | — |
| Show All Associations | actionSCTPShowAllAssociations | — |
| Filter this Association | actionSCTPFilterThisAssociation | — |

## menuBar > Telephony > SCTP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Analyse this Association | actionSCTPAnalyseThisAssociation | — |
| Show All Associations | actionSCTPShowAllAssociations | — |
| Filter this Association | actionSCTPFilterThisAssociation | — |

## menuBar > Statistics > BACnet

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Packets sorted by Instance ID | actionStatisticsBACappInstanceId | — |
| Packets sorted by IP | actionStatisticsBACappIP | — |
| Packets sorted by object type | actionStatisticsBACappObjectId | — |
| Packets sorted by service | actionStatisticsBACappService | — |

## menuBar > Statistics > DNS

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| General | actionStatisticsDNS | — |
| Query-Response | actionStatisticsDNS_QR | — |

## menuBar > Statistics > HTTP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Packet Counter | actionStatisticsHTTPPacketCounter | — |
| Requests | actionStatisticsHTTPRequests | — |
| Load Distribution | actionStatisticsHTTPLoadDistribution | — |
| Request Sequences | actionStatisticsHTTPRequestSequences | — |

## menuBar > Statistics > SOME/IP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| SOME/IP Messages | actionStatisticsSOMEIPmessages | — |
| SOME/IP-SD Entries | actionStatisticsSOMEIPSDentries | — |

## menuBar > Statistics > DTN

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| LTP | actionStatisticsLTP | — |
| BPv7 | actionStatisticsBPv7 | — |

## menuBar > Telephony

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| ISUP Messages | actionTelephonyISUPMessages | — |
| SMPP Operations | actionTelephonySMPPOperations | — |
| UCP Messages | actionTelephonyUCPMessages | — |
| F1AP | actionTelephonyF1APMessages | — |
| NGAP | actionTelephonyNGAPMessages | — |
| E2AP | actionTelephonyE2APMessages | — |
| VoIP Calls | actionTelephonyVoipCalls | — |
| IAX2 Stream Analysis | actionTelephonyIax2StreamAnalysis | — |

## menuBar > Telephony > Osmux

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Packet Counter | actionTelephonyOsmuxPacketCounter | — |

## menuBar > Telephony > RTSP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Packet Counter | actionTelephonyRTSPPacketCounter | — |

## Context / other actions

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| 29West | action29West | — |
| MAP Summary | actionTelephonyGsmMapSummary | — |
| MAC Statistics | actionTelephonyLteMacStatistics | — |
| RLC Statistics | actionTelephonyLteRlcStatistics | — |
| RLC Graph | actionTelephonyLteRlcGraph | — |
| MTP3 Summary | actionTelephonyMtp3Summary | — |
| SIP Flows | actionTelephonySipFlows | — |
| Show Linked Packet in New Window | actionContextShowLinkedPacketInNewWindow | — |
| Wiki Protocol Page | actionContextWikiProtocolPage | — |
| Filter Field Reference | actionContextFilterFieldReference | — |
| Appearance Mode | actionViewAppearanceMode | — |

## menuBar > Statistics > 29West > Topics

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Advertisements by Topic | actionStatistics29WestTopics_Advertisements_by_Topic | — |
| Advertisements by Source | actionStatistics29WestTopics_Advertisements_by_Source | — |
| Advertisements by Transport | actionStatistics29WestTopics_Advertisements_by_Transport | — |
| Queries by Topic | actionStatistics29WestTopics_Queries_by_Topic | — |
| Queries by Receiver | actionStatistics29WestTopics_Queries_by_Receiver | — |
| Wildcard Queries by Pattern | actionStatistics29WestTopics_Wildcard_Queries_by_Pattern | — |
| Wildcard Queries by Receiver | actionStatistics29WestTopics_Wildcard_Queries_by_Receiver | — |

## menuBar > Statistics > 29West > Queues

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Advertisements by Queue | actionStatistics29WestQueues_Advertisements_by_Queue | — |
| Advertisements by Source | actionStatistics29WestQueues_Advertisements_by_Source | — |
| Queries by Queue | actionStatistics29WestQueues_Queries_by_Queue | — |
| Queries by Receiver | actionStatistics29WestQueues_Queries_by_Receiver | — |

## menuBar > Statistics > 29West > UIM

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Streams | actionStatistics29WestUIM_Streams | — |

## menuBar > Statistics > 29West

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| LBT-RM | actionStatistics29WestLBTRM | — |
| LBT-RU | actionStatistics29WestLBTRU | — |

## menuBar > View > Zoom

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Zoom In | actionViewZoomIn | Ctrl++ |
| Zoom Out | actionViewZoomOut | Ctrl+- |
| Normal Size | actionViewNormalSize | Ctrl+0 |

## menuBar > View > Time Display Format

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Date and Time of Day (1970-01-01 01:02:03.123456) | actionViewTimeDisplayFormatDateYMDandTimeOfDay | Ctrl+Alt+1 |
| Year, Day of Year, and Time of Day (1970/001 01:02:03.123456) | actionViewTimeDisplayFormatDateYDOYandTimeOfDay | — |
| Time of Day (01:02:03.123456) | actionViewTimeDisplayFormatTimeOfDay | Ctrl+Alt+2 |
| Seconds Since 1970-01-01 | actionViewTimeDisplayFormatSecondsSinceEpoch | Ctrl+Alt+3 |
| Seconds Since Capture Start | actionViewTimeDisplayFormatSecondsSinceCaptureStart | — |
| Seconds Since First Captured Packet | actionViewTimeDisplayFormatSecondsSinceFirstCapturedPacket | Ctrl+Alt+4 |
| Seconds Since Previous Captured Packet | actionViewTimeDisplayFormatSecondsSincePreviousCapturedPacket | Ctrl+Alt+5 |
| Seconds Since Previous Displayed Packet | actionViewTimeDisplayFormatSecondsSincePreviousDisplayedPacket | Ctrl+Alt+6 |
| UTC Date and Time of Day (1970-01-01 01:02:03.123456Z) | actionViewTimeDisplayFormatUTCDateYMDandTimeOfDay | Ctrl+Alt+7 |
| UTC Year, Day of Year, and Time of Day (1970/001 01:02:03.123456Z) | actionViewTimeDisplayFormatUTCDateYDOYandTimeOfDay | — |
| UTC Time of Day (01:02:03.123456Z) | actionViewTimeDisplayFormatUTCTimeOfDay | Ctrl+Alt+8 |
| Automatic (from capture file) | actionViewTimeDisplayFormatPrecisionAutomatic | — |
| Seconds | actionViewTimeDisplayFormatPrecisionSeconds | — |
| Tenths of a second | actionViewTimeDisplayFormatPrecision100Milliseconds | — |
| Hundredths of a second | actionViewTimeDisplayFormatPrecision10Milliseconds | — |
| Milliseconds | actionViewTimeDisplayFormatPrecisionMilliseconds | — |
| Tenths of a millisecond | actionViewTimeDisplayFormatPrecision100Microseconds | — |
| Hundredths of a millisecond | actionViewTimeDisplayFormatPrecision10Microseconds | — |
| Microseconds | actionViewTimeDisplayFormatPrecisionMicroseconds | — |
| Tenths of a microsecond | actionViewTimeDisplayFormatPrecision100Nanoseconds | — |
| Hundredths of a microsecond | actionViewTimeDisplayFormatPrecision10Nanoseconds | — |
| Nanoseconds | actionViewTimeDisplayFormatPrecisionNanoseconds | — |
| Display Seconds With Hours and Minutes | actionViewTimeDisplaySecondsWithHoursAndMinutes | — |

## menuBar > View > Name Resolution

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Resolve Physical Addresses | actionViewNameResolutionPhysical | — |
| Resolve Network Addresses | actionViewNameResolutionNetwork | — |
| Resolve Transport Addresses | actionViewNameResolutionTransport | — |
| Edit Resolved Name | actionViewEditResolvedName | — |

## menuBar > View > Internals

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Conversation Hash Tables | actionViewInternalsConversationHashTables | — |
| Dissector Tables | actionViewInternalsDissectorTables | — |
| Supported Protocols | actionViewInternalsSupportedProtocols | — |
| Keyboard Shortcuts | actionViewInternalsKeyboardShortcuts | — |
| Theme Debug | actionViewInternalsThemeDebug | — |
| Theme Designer… | actionViewInternalsThemeDesigner | — |

## menuBar > Telephony > RTP

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| RTP Streams | actionTelephonyRtpStreams | — |
| RTP Stream Analysis | actionTelephonyRtpStreamAnalysis | — |
| RTP Player | actionTelephonyRtpPlayer | — |

## menuBar > Wireless

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Bluetooth ATT Server Attributes | actionBluetoothATT_Server_Attributes | — |
| Bluetooth Devices | actionBluetoothDevices | — |
| Bluetooth HCI Summary | actionBluetoothHCI_Summary | — |
| WLAN Traffic | actionWirelessWlanStatistics | — |

## menuBar > Telephony > ANSI

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| No ANSI statistics registered | actionTelephonyANSIPlaceholder | — |

## menuBar > Telephony > GSM

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| No GSM statistics registered | actionTelephonyGSMPlaceholder | — |

## menuBar > Telephony > 3GPP Uu

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| No LTE statistics registered | actionTelephonyLTEPlaceholder | — |

## menuBar > Telephony > MTP3

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| No MTP3 statistics registered | actionTelephonyMTP3Placeholder | — |

## menuBar > View > Colorize Conversation

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Color 1 | actionViewColorizeConversation1 | Ctrl+1 |
| Color 2 | actionViewColorizeConversation2 | Ctrl+2 |
| Color 3 | actionViewColorizeConversation3 | Ctrl+3 |
| Color 4 | actionViewColorizeConversation4 | Ctrl+4 |
| Color 5 | actionViewColorizeConversation5 | Ctrl+5 |
| Color 6 | actionViewColorizeConversation6 | Ctrl+6 |
| Color 7 | actionViewColorizeConversation7 | Ctrl+7 |
| Color 8 | actionViewColorizeConversation8 | Ctrl+8 |
| Color 9 | actionViewColorizeConversation9 | Ctrl+9 |
| Color 10 | actionViewColorizeConversation10 | — |
| New Coloring Rule… | actionViewColorizeNewColoringRule | — |
| Reset Colorization | actionViewColorizeResetColorization | Ctrl+Space |

## displayFilterToolBar

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| （无静态标签） | actionNewDisplayFilterExpression | — |

## menuBar > Tools

| 功能 | 动作 ID | 快捷键 |
|---|---|---|
| Firewall ACL Rules | actionToolsFirewallAclRules | — |
| Credentials | actionToolsCredentials | — |
| MAC Address Blocks | actionToolsMacLookup | — |
| TLS Keylog Launcher | actionToolsTLSKeylog | — |

## Qt 窗体清单

| 窗体类 | 标题 | 源文件 | 动作数 |
|---|---|---|---|
| AboutDialog | About Wireshark | ui/qt/about_dialog.ui | 0 |
| AddressEditorFrame | Frame | ui/qt/address_editor_frame.ui | 0 |
| BluetoothAttServerAttributesDialog | Bluetooth ATT Server Attributes | ui/qt/bluetooth_att_server_attributes_dialog.ui | 6 |
| BluetoothDeviceDialog | Bluetooth Device | ui/qt/bluetooth_device_dialog.ui | 6 |
| BluetoothDevicesDialog | Bluetooth Devices | ui/qt/bluetooth_devices_dialog.ui | 6 |
| BluetoothHciSummaryDialog | Bluetooth HCI Summary | ui/qt/bluetooth_hci_summary_dialog.ui | 6 |
| CaptureCommentDialog | — | ui/qt/capture_comment_dialog.ui | 0 |
| CaptureFilePropertiesDialog | — | ui/qt/capture_file_properties_dialog.ui | 0 |
| CaptureInfoDialog | — | ui/qt/capture_info_dialog.ui | 0 |
| CaptureOptionsDialog | — | ui/qt/capture_options_dialog.ui | 0 |
| CapturePreferencesFrame | Frame | ui/qt/capture_preferences_frame.ui | 0 |
| ColoringRulesDialog | Dialog | ui/qt/coloring_rules_dialog.ui | 0 |
| ColumnEditorFrame | Frame | ui/qt/column_editor_frame.ui | 0 |
| ColumnPreferencesFrame | Frame | ui/qt/column_preferences_frame.ui | 0 |
| CompiledFilterOutput | Compiled Filter Output | ui/qt/compiled_filter_output.ui | 0 |
| ConversationHashTablesDialog | Dialog | ui/qt/conversation_hash_tables_dialog.ui | 0 |
| CredentialsDialog | Wireshark - Credentials | ui/qt/credentials_dialog.ui | 0 |
| DecodeAsDialog | — | ui/qt/decode_as_dialog.ui | 0 |
| DisplayFilterExpressionDialog | Dialog | ui/qt/display_filter_expression_dialog.ui | 0 |
| DissectorTablesDialog | Dialog | ui/qt/dissector_tables_dialog.ui | 0 |
| DistributionDialog | Dialog | ui/qt/distribution_dialog.ui | 3 |
| EnabledProtocolsDialog | Dialog | ui/qt/enabled_protocols_dialog.ui | 0 |
| ExpertInfoDialog | Dialog | ui/qt/expert_info_dialog.ui | 5 |
| ExportObjectDialog | Dialog | ui/qt/export_object_dialog.ui | 0 |
| ExportPDUDialog | Dialog | ui/qt/export_pdu_dialog.ui | 0 |
| ExtcapOptionsDialog | — | ui/qt/extcap_options_dialog.ui | 0 |
| FileSetDialog | Dialog | ui/qt/file_set_dialog.ui | 0 |
| FilterDialog | Dialog | ui/qt/filter_dialog.ui | 0 |
| FilterExpressionFrame | Frame | ui/qt/filter_expression_frame.ui | 0 |
| FirewallRulesDialog | — | ui/qt/firewall_rules_dialog.ui | 0 |
| FollowStreamDialog | Follow Stream | ui/qt/follow_stream_dialog.ui | 0 |
| FontColorPreferencesFrame | Frame | ui/qt/font_color_preferences_frame.ui | 0 |
| FontPreferencesFrame | Frame | ui/qt/font_preferences_frame.ui | 0 |
| FontSelectionDialog | Font | ui/qt/font_selection_dialog.ui | 0 |
| FunnelStringDialog | Dialog | ui/qt/funnel_string_dialog.ui | 0 |
| FunnelTextDialog | Dialog | ui/qt/funnel_text_dialog.ui | 0 |
| GsmMapSummaryDialog | Dialog | ui/qt/gsm_map_summary_dialog.ui | 0 |
| Iax2AnalysisDialog | Dialog | ui/qt/iax2_analysis_dialog.ui | 9 |
| ImportTextDialog | — | ui/qt/import_text_dialog.ui | 0 |
| ImsiListDialog | IMSI List | ui/qt/imsi_list_dialog.ui | 0 |
| InPacketFindBar | — | ui/qt/in_packet_find_bar.ui | 0 |
| InterfaceFrame | Frame | ui/qt/interface_frame.ui | 0 |
| InterfaceToolbar | Frame | ui/qt/interface_toolbar.ui | 0 |
| IOConsoleDialog | Dialog | ui/qt/io_console_dialog.ui | 0 |
| IOGraphDialog | Dialog | ui/qt/io_graph_dialog.ui | 27 |
| KeyboardShortcutsDialog | Keyboard Shortcuts | ui/qt/keyboard_shortcuts_dialog.ui | 0 |
| LayoutPreferencesFrame | Frame | ui/qt/layout_preferences_frame.ui | 0 |
| LBMLBTRMTransportDialog | LBT-RM Transport Statistics | ui/qt/lbm_lbtrm_transport_dialog.ui | 23 |
| LBMLBTRUTransportDialog | LBT-RU Transport Statistics | ui/qt/lbm_lbtru_transport_dialog.ui | 44 |
| LBMStreamDialog | Dialog | ui/qt/lbm_stream_dialog.ui | 2 |
| LteRlcGraphDialog | Dialog | ui/qt/lte_rlc_graph_dialog.ui | 21 |
| LuaDebuggerDialog | Lua Debugger | ui/qt/lua_debugger/lua_debugger_dialog.ui | 15 |
| LuaDebuggerErrorFrame | — | ui/qt/lua_debugger/lua_debugger_error_frame.ui | 0 |
| LuaDebuggerFindFrame | — | ui/qt/lua_debugger/lua_debugger_find_frame.ui | 0 |
| LuaDebuggerGoToLineFrame | — | ui/qt/lua_debugger/lua_debugger_goto_line_frame.ui | 0 |
| MainWindowPreferencesFrame | Frame | ui/qt/main_window_preferences_frame.ui | 0 |
| ManageInterfacesDialog | Manage Interfaces | ui/qt/manage_interfaces_dialog.ui | 0 |
| ManufDialog | MAC Address Blocks | ui/qt/manuf_dialog.ui | 0 |
| ModulePreferencesScrollArea | ScrollArea | ui/qt/module_preferences_scroll_area.ui | 0 |
| Mtp3SummaryDialog | Dialog | ui/qt/mtp3_summary_dialog.ui | 0 |
| PacketCommentDialog | — | ui/qt/packet_comment_dialog.ui | 0 |
| PacketDialog | Dialog | ui/qt/packet_dialog.ui | 1 |
| PacketFormatCArraysGroupBox | GroupBox | ui/qt/packet_format_carrays_group_box.ui | 0 |
| PacketFormatCSVGroupBox | GroupBox | ui/qt/packet_format_csv_group_box.ui | 0 |
| PacketFormatTextGroupBox | GroupBox | ui/qt/packet_format_group_box.ui | 0 |
| PacketFormatJSONGroupBox | GroupBox | ui/qt/packet_format_json_group_box.ui | 0 |
| PacketRangeGroupBox | Form | ui/qt/packet_range_group_box.ui | 0 |
| PlotDialog | Dialog | ui/qt/plot_dialog.ui | 34 |
| PreferenceEditorFrame | Frame | ui/qt/preference_editor_frame.ui | 0 |
| PreferencesDialog | — | ui/qt/preferences_dialog.ui | 0 |
| PrintDialog | — | ui/qt/print_dialog.ui | 0 |
| ProfileDialog | — | ui/qt/profile_dialog.ui | 0 |
| ProgressFrame | Frame | ui/qt/progress_frame.ui | 0 |
| ProtocolHierarchyDialog | Dialog | ui/qt/protocol_hierarchy_dialog.ui | 5 |
| RemoteCaptureDialog | Remote Interface | ui/qt/remote_capture_dialog.ui | 0 |
| RemoteSettingsDialog | Remote Capture Settings | ui/qt/remote_settings_dialog.ui | 0 |
| ResolvedAddressesDialog | Dialog | ui/qt/resolved_addresses_dialog.ui | 10 |
| RsaKeysFrame | — | ui/qt/rsa_keys_frame.ui | 0 |
| RtpAnalysisDialog | Dialog | ui/qt/rtp_analysis_dialog.ui | 10 |
| RtpPlayerDialog | RTP Player | ui/qt/rtp_player_dialog.ui | 33 |
| RtpStreamDialog | Dialog | ui/qt/rtp_stream_dialog.ui | 15 |
| SCTPAllAssocsDialog | Wireshark - SCTP Associations | ui/qt/sctp_all_assocs_dialog.ui | 0 |
| SCTPAssocAnalyseDialog | Wireshark - Analyse Association | ui/qt/sctp_assoc_analyse_dialog.ui | 0 |
| SCTPChunkStatisticsDialog | Dialog | ui/qt/sctp_chunk_statistics_dialog.ui | 3 |
| SCTPGraphArwndDialog | SCTP Graph | ui/qt/sctp_graph_arwnd_dialog.ui | 1 |
| SCTPGraphByteDialog | SCTP Graph | ui/qt/sctp_graph_byte_dialog.ui | 1 |
| SCTPGraphDialog | SCTP Graph | ui/qt/sctp_graph_dialog.ui | 1 |
| SearchFrame | Frame | ui/qt/search_frame.ui | 0 |
| SequenceDialog | — | ui/qt/sequence_dialog.ui | 20 |
| ShowPacketBytesDialog | Show Packet Bytes | ui/qt/show_packet_bytes_dialog.ui | 0 |
| StripHeadersDialog | Dialog | ui/qt/strip_headers_dialog.ui | 0 |
| SupportedProtocolsDialog | Dialog | ui/qt/supported_protocols_dialog.ui | 0 |
| TaggingRulesDialog | Dialog | ui/qt/tagging_rules_dialog.ui | 0 |
| TapParameterDialog | Dialog | ui/qt/tap_parameter_dialog.ui | 2 |
| TCPStreamDialog | Dialog | ui/qt/tcp_stream_dialog.ui | 34 |
| ThemeDesignerDialog | Theme Designer | ui/qt/theme_designer_dialog.ui | 0 |
| ThemeImportErrorDialog | — | ui/qt/theme_import_error_dialog.ui | 0 |
| ThemeNameDialog | — | ui/qt/theme_name_dialog.ui | 0 |
| TimeShiftDialog | — | ui/qt/time_shift_dialog.ui | 0 |
| TLSKeylogDialog | Dialog | ui/qt/tlskeylog_launcher_dialog.ui | 0 |
| TrafficTableDialog | — | ui/qt/traffic_table_dialog.ui | 0 |
| UatDialog | — | ui/qt/uat_dialog.ui | 0 |
| UatFrame | Frame | ui/qt/uat_frame.ui | 0 |
| VoipCallsDialog | VoIP Calls | ui/qt/voip_calls_dialog.ui | 8 |
| WelcomePage | Form | ui/qt/welcome_page.ui | 0 |
| WelcomePagePreferencesFrame | Frame | ui/qt/welcome_page_preferences_frame.ui | 0 |
| CaptureCardWidget | — | ui/qt/widgets/capture_card_widget.ui | 0 |
| FontSelectionWidget | — | ui/qt/widgets/font_selection_widget.ui | 0 |
| LearnCardWidget | — | ui/qt/widgets/learn_card_widget.ui | 0 |
| ThemeColorEditor | — | ui/qt/widgets/theme_color_editor.ui | 0 |
| ThemeWelcomePreview | — | ui/qt/widgets/theme_welcome_preview.ui | 0 |
| WelcomeHeaderWidget | Form | ui/qt/widgets/welcome_header_widget.ui | 0 |
| WirelessFrame | Frame | ui/qt/wireless_frame.ui | 0 |
| WiresharkMainWindow | Wireshark | ui/qt/wireshark_main_window.ui | 270 |

详见 actions.csv、action-references.csv 与 dynamic-sites.csv。
