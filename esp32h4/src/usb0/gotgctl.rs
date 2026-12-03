#[doc = "Register `GOTGCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GOTGCTL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Mode: Device only Session Request Success (SesReqScs) The core sets this bit when a session request initiation is successful. - 1'b0: Session request failure - 1'b1: Session request success"]
    #[inline(always)]
    pub fn sesreqscs(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Mode: Device only Session Request (SesReq) The application sets this bit to initiate a session request on the USB. The application can clear this bit by writing a 0 when the Host Negotiation Success Status Change bit in the OTG Interrupt register (GOTGINT.HstNegSucStsChng) is SET. The core clears this bit when the HstNegSucStsChng bit is cleared. If you use the USB 1.1 Full-Speed Serial Transceiver interface to initiate the session request, the application must wait until the VBUS discharges to 0.2 V, after the B-Session Valid bit in this register (GOTGCTL.BSesVld) is cleared. This discharge time varies between different PHYs and can be obtained from the PHY vendor. - 1'b0: No session request - 1'b1: Session request"]
    #[inline(always)]
    pub fn sesreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Mode: Host only VBUS Valid Override Enable (VbvalidOvEn) This bit is used to enable/disable the software to override the Bvalid signal using the GOTGCTL.VbvalidOvVal. - 1'b1 : Internally Bvalid received from the PHY is overridden with GOTGCTL.VbvalidOvVal. - 1'b0 : Override is disabled and bvalid signal from the respective PHY selected is used internally by the controller."]
    #[inline(always)]
    pub fn vbvalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Mode: Host only VBUS Valid OverrideValue (VbvalidOvVal) This bit is used to set Override value for vbusvalid signal when GOTGCTL.VbvalidOvEn is set. - 1'b0 : vbusvalid value is 1'b0 when GOTGCTL.VbvalidOvEn =1 - 1'b1 : vbusvalid value is 1'b1 when GOTGCTL.VbvalidOvEn =1"]
    #[inline(always)]
    pub fn vbvalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Mode: Host only A-Peripheral Session Valid Override Enable (AvalidOvEn) This bit is used to enable/disable the software to override the Avalid signal using the GOTGCTL.AvalidOvVal. - 1'b1: Internally Avalid received from the PHY is overridden with GOTGCTL.AvalidOvVal. - 1'b0: Override is disabled and avalid signal from the respective PHY selected is used internally by the core"]
    #[inline(always)]
    pub fn avalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Mode: Host only A-Peripheral Session Valid OverrideValue (AvalidOvVal) This bit is used to set Override value for Avalid signal when GOTGCTL.AvalidOvEn is set. - 1'b0 : Avalid value is 1'b0 when GOTGCTL.AvalidOvEn =1 - 1'b1 : Avalid value is 1'b1 when GOTGCTL.AvalidOvEn =1"]
    #[inline(always)]
    pub fn avalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Mode: Device only B-Peripheral Session Valid Override Value (BvalidOvEn) This bit is used to enable/disable the software to override the Bvalid signal using the GOTGCTL.BvalidOvVal. - 1'b1 : Internally Bvalid received from the PHY is overridden with GOTGCTL.BvalidOvVal. - 1'b0 : Override is disabled and bvalid signal from the respective PHY selected is used internally by the force"]
    #[inline(always)]
    pub fn bvalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Mode: Device only B-Peripheral Session Valid OverrideValue (BvalidOvVal) This bit is used to set Override value for Bvalid signal when GOTGCTL.BvalidOvEn is set. - 1'b0 : Bvalid value is 1'b0 when GOTGCTL.BvalidOvEn =1 - 1'b1 : Bvalid value is 1'b1 when GOTGCTL.BvalidOvEn =1"]
    #[inline(always)]
    pub fn bvalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Mode: HNP-capable Device Host Negotiation Success (HstNegScs) The controller sets this bit when host negotiation is successful. The controller clears this bit when the HNP Request (HNPReq) bit in this register is set. - 1'b0: Host negotiation failure - 1'b1: Host negotiation success"]
    #[inline(always)]
    pub fn hstnegscs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Mode: HNP Capable OTG Device HNP Request (HNPReq) The application sets this bit to initiate an HNP request to the connected USB host. The application can clear this bit by writing a 0 when the Host Negotiation Success Status Change bit in the OTG Interrupt register (GOTGINT.HstNegSucStsChng) is SET. The controller clears this bit when the HstNegSucStsChng bit is cleared. - 1'b0: No HNP request - 1'b1: HNP request"]
    #[inline(always)]
    pub fn hnpreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Mode: HNP Capable OTG Host Host Set HNP Enable (HstSetHNPEn) The application sets this bit when it has successfully enabled HNP (using the SetFeature.SetHNPEnable command) on the connected device. - 1'b0: Host Set HNP is not enabled - 1'b1: Host Set HNP is enabled"]
    #[inline(always)]
    pub fn hstsethnpen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Mode: HNP Capable OTG Device Device HNP Enabled (DevHNPEn) The application sets this bit when it successfully receives a SetFeature.SetHNPEnable command from the connected USB host. - 1'b0: HNP is not enabled in the application - 1'b1: HNP is enabled in the application"]
    #[inline(always)]
    pub fn devhnpen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Mode: SRP Capable Host Embedded Host Enable (EHEn) It is used to select between OTG A Device state Machine and Embedded Host state machine. - 1'b0: OTG A Device state machine is selected - 1'b1: Embedded Host State Machine is selected Note: This field is valid only in SRP-Capable OTG Mode (OTG_MODE=0,1)."]
    #[inline(always)]
    pub fn ehen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 15 - Mode: Host and Device Debounce Filter Bypass Bypass Debounce filters for avalid, bvalid, vbusvalid, sessend, iddig signals when enabled. - 1'b0: Disabled - 1'b1: Enabled Note: This register bit is valid only when debounce filters are present in core."]
    #[inline(always)]
    pub fn dbncefltrbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Mode: Host and Device Connector ID Status (ConIDSts) Indicates the connector ID status on a connect event. - 1'b0: The core is in A-Device mode. - 1'b1: The core is in B-Device mode. Note: The reset value of this register field can be read only after the PHY clock is stable, or if IDDIG_FILTER is enabled, wait for the filter timer to expire to read the correct reset value which ever event is later. Reset: - 1'b0: in host only mode (OTG_MODE = 5 or 6) - 1'b1: in all other configurations"]
    #[inline(always)]
    pub fn conidsts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Mode: Host only Long/Short Debounce Time (DbncTime) Indicates the debounce time of a detected connection. - 1'b0: Long debounce time, used for physical connections (100 ms + 2.5 micro-sec) - 1'b1: Short debounce time, used for soft connections (2.5 micro-sec)"]
    #[inline(always)]
    pub fn dbnctime(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Mode: Host only A-Session Valid (ASesVld) Indicates the Host mode transceiver status. - 1'b0: A-session is not valid - 1'b1: A-session is valid Note: If you do not enabled OTG features (such as SRP and HNP), the read reset value will be 1. The vbus assigns the values internally for non-SRP or non-HNP configurations. In case of OTG_MODE=0, the reset value of this bit is 1'b0."]
    #[inline(always)]
    pub fn asesvld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Mode: Device only B-Session Valid (BSesVld) Indicates the Device mode transceiver status. - 1'b0: B-session is not valid. - 1'b1: B-session is valid. In OTG mode, you can use this bit to determine if the device is connected or disconnected. Note: - If you do not enable OTG features (such as SRP and HNP), the read reset value will be 1.The vbus assigns the values internally for non- SRP or non-HNP configurations. - In case of OTG_MODE=0, the reset value of this bit is 1'b0. - The reset value of this register field can be read only after the PHY clock is stable, or if IDDIG_FILTER is enabled, wait for the filter timer to expire to read the correct reset value which ever event is later."]
    #[inline(always)]
    pub fn bsesvld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - OTG Version (OTGVer) Indicates the OTG revision. - 1'b0: OTG Version 1.3. In this version the core supports Data line pulsing and VBus pulsing for SRP. - 1'b1: OTG Version 2.0. In this version the core supports only Data line pulsing for SRP."]
    #[inline(always)]
    pub fn otgver(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Current Mode of Operation (CurMod) Mode: Host and Device Indicates the current mode. - 1'b0: Device mode - 1'b1: Host mode Reset: - 1'b1 in Host-only mode (OTG_MODE=5 or 6) - 1'b0 in all other configurations Note: The reset value of this register field can be read only after the PHY clock is stable, or if IDDIG_FILTER is enabled, wait for the filter timer to expire to read the correct reset value which ever event is later."]
    #[inline(always)]
    pub fn curmod(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Mode: Device only Session Request (SesReq) The application sets this bit to initiate a session request on the USB. The application can clear this bit by writing a 0 when the Host Negotiation Success Status Change bit in the OTG Interrupt register (GOTGINT.HstNegSucStsChng) is SET. The core clears this bit when the HstNegSucStsChng bit is cleared. If you use the USB 1.1 Full-Speed Serial Transceiver interface to initiate the session request, the application must wait until the VBUS discharges to 0.2 V, after the B-Session Valid bit in this register (GOTGCTL.BSesVld) is cleared. This discharge time varies between different PHYs and can be obtained from the PHY vendor. - 1'b0: No session request - 1'b1: Session request"]
    #[inline(always)]
    pub fn sesreq(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Mode: Host only VBUS Valid Override Enable (VbvalidOvEn) This bit is used to enable/disable the software to override the Bvalid signal using the GOTGCTL.VbvalidOvVal. - 1'b1 : Internally Bvalid received from the PHY is overridden with GOTGCTL.VbvalidOvVal. - 1'b0 : Override is disabled and bvalid signal from the respective PHY selected is used internally by the controller."]
    #[inline(always)]
    pub fn vbvalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Mode: Host only VBUS Valid OverrideValue (VbvalidOvVal) This bit is used to set Override value for vbusvalid signal when GOTGCTL.VbvalidOvEn is set. - 1'b0 : vbusvalid value is 1'b0 when GOTGCTL.VbvalidOvEn =1 - 1'b1 : vbusvalid value is 1'b1 when GOTGCTL.VbvalidOvEn =1"]
    #[inline(always)]
    pub fn vbvalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Mode: Host only A-Peripheral Session Valid Override Enable (AvalidOvEn) This bit is used to enable/disable the software to override the Avalid signal using the GOTGCTL.AvalidOvVal. - 1'b1: Internally Avalid received from the PHY is overridden with GOTGCTL.AvalidOvVal. - 1'b0: Override is disabled and avalid signal from the respective PHY selected is used internally by the core"]
    #[inline(always)]
    pub fn avalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Mode: Host only A-Peripheral Session Valid OverrideValue (AvalidOvVal) This bit is used to set Override value for Avalid signal when GOTGCTL.AvalidOvEn is set. - 1'b0 : Avalid value is 1'b0 when GOTGCTL.AvalidOvEn =1 - 1'b1 : Avalid value is 1'b1 when GOTGCTL.AvalidOvEn =1"]
    #[inline(always)]
    pub fn avalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Mode: Device only B-Peripheral Session Valid Override Value (BvalidOvEn) This bit is used to enable/disable the software to override the Bvalid signal using the GOTGCTL.BvalidOvVal. - 1'b1 : Internally Bvalid received from the PHY is overridden with GOTGCTL.BvalidOvVal. - 1'b0 : Override is disabled and bvalid signal from the respective PHY selected is used internally by the force"]
    #[inline(always)]
    pub fn bvalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Mode: Device only B-Peripheral Session Valid OverrideValue (BvalidOvVal) This bit is used to set Override value for Bvalid signal when GOTGCTL.BvalidOvEn is set. - 1'b0 : Bvalid value is 1'b0 when GOTGCTL.BvalidOvEn =1 - 1'b1 : Bvalid value is 1'b1 when GOTGCTL.BvalidOvEn =1"]
    #[inline(always)]
    pub fn bvalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 9 - Mode: HNP Capable OTG Device HNP Request (HNPReq) The application sets this bit to initiate an HNP request to the connected USB host. The application can clear this bit by writing a 0 when the Host Negotiation Success Status Change bit in the OTG Interrupt register (GOTGINT.HstNegSucStsChng) is SET. The controller clears this bit when the HstNegSucStsChng bit is cleared. - 1'b0: No HNP request - 1'b1: HNP request"]
    #[inline(always)]
    pub fn hnpreq(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Mode: HNP Capable OTG Host Host Set HNP Enable (HstSetHNPEn) The application sets this bit when it has successfully enabled HNP (using the SetFeature.SetHNPEnable command) on the connected device. - 1'b0: Host Set HNP is not enabled - 1'b1: Host Set HNP is enabled"]
    #[inline(always)]
    pub fn hstsethnpen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Mode: HNP Capable OTG Device Device HNP Enabled (DevHNPEn) The application sets this bit when it successfully receives a SetFeature.SetHNPEnable command from the connected USB host. - 1'b0: HNP is not enabled in the application - 1'b1: HNP is enabled in the application"]
    #[inline(always)]
    pub fn devhnpen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Mode: SRP Capable Host Embedded Host Enable (EHEn) It is used to select between OTG A Device state Machine and Embedded Host state machine. - 1'b0: OTG A Device state machine is selected - 1'b1: Embedded Host State Machine is selected Note: This field is valid only in SRP-Capable OTG Mode (OTG_MODE=0,1)."]
    #[inline(always)]
    pub fn ehen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 15 - Mode: Host and Device Debounce Filter Bypass Bypass Debounce filters for avalid, bvalid, vbusvalid, sessend, iddig signals when enabled. - 1'b0: Disabled - 1'b1: Enabled Note: This register bit is valid only when debounce filters are present in core."]
    #[inline(always)]
    pub fn dbncefltrbypass(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 20 - OTG Version (OTGVer) Indicates the OTG revision. - 1'b0: OTG Version 1.3. In this version the core supports Data line pulsing and VBus pulsing for SRP. - 1'b1: OTG Version 2.0. In this version the core supports only Data line pulsing for SRP."]
    #[inline(always)]
    pub fn otgver(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 20)
    }
}
#[doc = "`GOTGCTL` register"]
pub struct GOTGCTL_SPEC;
unsafe impl crate::RegisterSpec for GOTGCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0000;
}
