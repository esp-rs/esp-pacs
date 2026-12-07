#[doc = "Register `GOTGINT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GOTGINT` writer"]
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
    #[doc = "Bit 2 - Mode: Host and Device Session End Detected (SesEndDet) The controller sets this bit when the utmiotg_bvalid signal is deasserted. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn sesenddet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8 - Mode: Host and Device Session Request Success Status Change (SesReqSucStsChng) The core sets this bit on the success or failure of a session request. The application must read the Session Request Success bit in the OTG Control and Status register (GOTGCTL.SesReqScs) to check for success or failure. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn sesreqsucstschng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Mode: Host and Device Host Negotiation Success Status Change (HstNegSucStsChng) The core sets this bit on the success or failure of a USB host negotiation request. The application must read the Host Negotiation Success bit of the OTG Control and Status register (GOTGCTL.HstNegScs) to check for success or failure. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn hstnegsucstschng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 17 - Mode:Host and Device Host Negotiation Detected (HstNegDet) The core sets this bit when it detects a host negotiation request on the USB. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn hstnegdet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Mode: Host and Device A-Device Timeout Change (ADevTOUTChg) The core sets this bit to indicate that the A-device has timed out while waiting for the B-device to connect.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn adevtoutchg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Mode: Host only Debounce Done (DbnceDone) The core sets this bit when the debounce is completed after the device connect. The application can start driving USB reset after seeing this interrupt. This bit is only valid when the HNP Capable or SRP Capable bit is SET in the Core USB Configuration register (GUSBCFG.HNPCap or GUSBCFG.SRPCap, respectively). This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn dbncedone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - This bit when set indicates that there is a change in the value of at least one ACA pin value. This bit is present only if OTG_BC_SUPPORT=1, otherwise it is reserved."]
    #[inline(always)]
    pub fn multvalipchng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Mode: Host and Device Session End Detected (SesEndDet) The controller sets this bit when the utmiotg_bvalid signal is deasserted. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn sesenddet(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 8 - Mode: Host and Device Session Request Success Status Change (SesReqSucStsChng) The core sets this bit on the success or failure of a session request. The application must read the Session Request Success bit in the OTG Control and Status register (GOTGCTL.SesReqScs) to check for success or failure. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn sesreqsucstschng(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Mode: Host and Device Host Negotiation Success Status Change (HstNegSucStsChng) The core sets this bit on the success or failure of a USB host negotiation request. The application must read the Host Negotiation Success bit of the OTG Control and Status register (GOTGCTL.HstNegScs) to check for success or failure. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn hstnegsucstschng(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 17 - Mode:Host and Device Host Negotiation Detected (HstNegDet) The core sets this bit when it detects a host negotiation request on the USB. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn hstnegdet(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Mode: Host and Device A-Device Timeout Change (ADevTOUTChg) The core sets this bit to indicate that the A-device has timed out while waiting for the B-device to connect.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn adevtoutchg(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Mode: Host only Debounce Done (DbnceDone) The core sets this bit when the debounce is completed after the device connect. The application can start driving USB reset after seeing this interrupt. This bit is only valid when the HNP Capable or SRP Capable bit is SET in the Core USB Configuration register (GUSBCFG.HNPCap or GUSBCFG.SRPCap, respectively). This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn dbncedone(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - This bit when set indicates that there is a change in the value of at least one ACA pin value. This bit is present only if OTG_BC_SUPPORT=1, otherwise it is reserved."]
    #[inline(always)]
    pub fn multvalipchng(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 20)
    }
}
#[doc = "`GOTGINT` register"]
pub struct GOTGINT_SPEC;
unsafe impl crate::RegisterSpec for GOTGINT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
