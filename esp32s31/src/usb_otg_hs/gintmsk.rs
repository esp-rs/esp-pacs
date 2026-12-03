#[doc = "Register `GINTMSK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GINTMSK` writer"]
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
    #[doc = "Bit 1 - Mode: Host and Device Mode Mismatch Interrupt Mask (ModeMisMsk)"]
    #[inline(always)]
    pub fn modemismsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Mode: Host and Device OTG Interrupt Mask (OTGIntMsk)"]
    #[inline(always)]
    pub fn otgintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Mode: Host and Device Start of (micro)Frame Mask (SofMsk)"]
    #[inline(always)]
    pub fn sofmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Mode: Host and Device Receive FIFO Non-Empty Mask (RxFLvlMsk)"]
    #[inline(always)]
    pub fn rxflvlmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Mode: Host and Device Non-periodic TxFIFO Empty Mask (NPTxFEmpMsk)"]
    #[inline(always)]
    pub fn nptxfempmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Mode: Device only, Global Non-periodic IN NAK Effective Mask (GINNakEffMsk)"]
    #[inline(always)]
    pub fn ginnakeffmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Mode: Device only Global OUT NAK Effective Mask (GOUTNakEffMsk)"]
    #[inline(always)]
    pub fn goutnakeffmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 10 - Mode: Device only Early Suspend Mask (ErlySuspMsk)"]
    #[inline(always)]
    pub fn erlysuspmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Mode: Device only USB Suspend Mask (USBSuspMsk)"]
    #[inline(always)]
    pub fn usbsuspmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Mode: Device only USB Reset Mask (USBRstMsk)"]
    #[inline(always)]
    pub fn usbrstmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Mode: Device only Enumeration Done Mask (EnumDoneMsk)"]
    #[inline(always)]
    pub fn enumdonemsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Mode: Device only Isochronous OUT Packet Dropped Interrupt Mask (ISOOutDropMsk)"]
    #[inline(always)]
    pub fn isooutdropmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Mode: Device only End of Periodic Frame Interrupt Mask (EOPFMsk)"]
    #[inline(always)]
    pub fn eopfmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - Mode: Device only Endpoint Mismatch Interrupt Mask (EPMisMsk)"]
    #[inline(always)]
    pub fn epmismsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Mode: Device only IN Endpoints Interrupt Mask (IEPIntMsk)"]
    #[inline(always)]
    pub fn iepintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Mode: Device only OUT Endpoints Interrupt Mask (OEPIntMsk)"]
    #[inline(always)]
    pub fn oepintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 21 - Incomplete Periodic Transfer Mask (incomplPMsk) Mode: Host only Incomplete Isochronous OUT Transfer Interrupt Mask (incompISOOUTMsk) Mode: Device only"]
    #[inline(always)]
    pub fn incomplpmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Mode: Device only Data Fetch Suspended Mask (FetSuspMsk)"]
    #[inline(always)]
    pub fn fetsuspmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Mode: Device only Reset detected Interrupt Mask (ResetDetMsk)"]
    #[inline(always)]
    pub fn resetdetmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Mode: Host only Host Port Interrupt Mask (PrtIntMsk)"]
    #[inline(always)]
    pub fn prtintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Mode: Host only Host Channels Interrupt Mask (HChIntMsk)"]
    #[inline(always)]
    pub fn hchintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Mode: Host only Periodic TxFIFO Empty Mask (PTxFEmpMsk)"]
    #[inline(always)]
    pub fn ptxfempmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - Mode: Host and Device Connector ID Status Change Mask (ConIDStsChngMsk)"]
    #[inline(always)]
    pub fn conidstschngmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Mode: Host and Device Disconnect Detected Interrupt Mask (DisconnIntMsk)"]
    #[inline(always)]
    pub fn disconnintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Mode: Host and Device Session Request/New Session Detected Interrupt Mask (SessReqIntMsk)"]
    #[inline(always)]
    pub fn sessreqintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Mode: Host and Device Resume/Remote Wakeup Detected Interrupt Mask (WkUpIntMsk) The WakeUp bit is used for LPM state wake up in a way similar to that of wake up in suspend state."]
    #[inline(always)]
    pub fn wkupintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Mode: Host and Device Mode Mismatch Interrupt Mask (ModeMisMsk)"]
    #[inline(always)]
    pub fn modemismsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Mode: Host and Device OTG Interrupt Mask (OTGIntMsk)"]
    #[inline(always)]
    pub fn otgintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Mode: Host and Device Start of (micro)Frame Mask (SofMsk)"]
    #[inline(always)]
    pub fn sofmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Mode: Host and Device Receive FIFO Non-Empty Mask (RxFLvlMsk)"]
    #[inline(always)]
    pub fn rxflvlmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Mode: Host and Device Non-periodic TxFIFO Empty Mask (NPTxFEmpMsk)"]
    #[inline(always)]
    pub fn nptxfempmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Mode: Device only, Global Non-periodic IN NAK Effective Mask (GINNakEffMsk)"]
    #[inline(always)]
    pub fn ginnakeffmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Mode: Device only Global OUT NAK Effective Mask (GOUTNakEffMsk)"]
    #[inline(always)]
    pub fn goutnakeffmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 10 - Mode: Device only Early Suspend Mask (ErlySuspMsk)"]
    #[inline(always)]
    pub fn erlysuspmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Mode: Device only USB Suspend Mask (USBSuspMsk)"]
    #[inline(always)]
    pub fn usbsuspmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Mode: Device only USB Reset Mask (USBRstMsk)"]
    #[inline(always)]
    pub fn usbrstmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Mode: Device only Enumeration Done Mask (EnumDoneMsk)"]
    #[inline(always)]
    pub fn enumdonemsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Mode: Device only Isochronous OUT Packet Dropped Interrupt Mask (ISOOutDropMsk)"]
    #[inline(always)]
    pub fn isooutdropmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Mode: Device only End of Periodic Frame Interrupt Mask (EOPFMsk)"]
    #[inline(always)]
    pub fn eopfmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 17 - Mode: Device only Endpoint Mismatch Interrupt Mask (EPMisMsk)"]
    #[inline(always)]
    pub fn epmismsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Mode: Device only IN Endpoints Interrupt Mask (IEPIntMsk)"]
    #[inline(always)]
    pub fn iepintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Mode: Device only OUT Endpoints Interrupt Mask (OEPIntMsk)"]
    #[inline(always)]
    pub fn oepintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 21 - Incomplete Periodic Transfer Mask (incomplPMsk) Mode: Host only Incomplete Isochronous OUT Transfer Interrupt Mask (incompISOOUTMsk) Mode: Device only"]
    #[inline(always)]
    pub fn incomplpmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Mode: Device only Data Fetch Suspended Mask (FetSuspMsk)"]
    #[inline(always)]
    pub fn fetsuspmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Mode: Device only Reset detected Interrupt Mask (ResetDetMsk)"]
    #[inline(always)]
    pub fn resetdetmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Mode: Host only Host Port Interrupt Mask (PrtIntMsk)"]
    #[inline(always)]
    pub fn prtintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Mode: Host only Host Channels Interrupt Mask (HChIntMsk)"]
    #[inline(always)]
    pub fn hchintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Mode: Host only Periodic TxFIFO Empty Mask (PTxFEmpMsk)"]
    #[inline(always)]
    pub fn ptxfempmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 28 - Mode: Host and Device Connector ID Status Change Mask (ConIDStsChngMsk)"]
    #[inline(always)]
    pub fn conidstschngmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Mode: Host and Device Disconnect Detected Interrupt Mask (DisconnIntMsk)"]
    #[inline(always)]
    pub fn disconnintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Mode: Host and Device Session Request/New Session Detected Interrupt Mask (SessReqIntMsk)"]
    #[inline(always)]
    pub fn sessreqintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Mode: Host and Device Resume/Remote Wakeup Detected Interrupt Mask (WkUpIntMsk) The WakeUp bit is used for LPM state wake up in a way similar to that of wake up in suspend state."]
    #[inline(always)]
    pub fn wkupintmsk(&mut self) -> crate::BitWriter<'_, GINTMSK_SPEC> {
        <crate::BitWriter<'_, GINTMSK_SPEC>>::new(self, 31)
    }
}
#[doc = "`GINTMSK` register"]
pub struct GINTMSK_SPEC;
unsafe impl crate::RegisterSpec for GINTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
