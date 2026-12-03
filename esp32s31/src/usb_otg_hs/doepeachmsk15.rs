#[doc = "Register `DOEPEACHMSK15` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DOEPEACHMSK15` writer"]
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
    #[doc = "Bit 0 - Transfer Completed Interrupt Mask (XferComplMsk)"]
    #[inline(always)]
    pub fn xfercomplmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Endpoint Disabled Interrupt Mask (EPDisbldMsk)"]
    #[inline(always)]
    pub fn epdisbldmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - AHB Error (AHBErrMsk)"]
    #[inline(always)]
    pub fn ahberrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - SETUP Phase Done Mask (SetUPMsk) Applies to control endpoints only."]
    #[inline(always)]
    pub fn setupmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - OUT Token Received when Endpoint Disabled Mask (OUTTknEPdisMsk) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn outtknepdismsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Status Phase Received Mask (StsPhsRcvdMsk) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn stsphsrcvdmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Back-to-Back SETUP Packets Received Mask (Back2BackSETup) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn back2backsetup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - OUT Packet Error Mask (OutPktErrMsk)"]
    #[inline(always)]
    pub fn outpkterrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - BNA interrupt Mask (BnaOutIntrMsk)"]
    #[inline(always)]
    pub fn bnaoutintrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Babble Error interrupt Mask (BbleErrMsk)"]
    #[inline(always)]
    pub fn bbleerrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NAK interrupt Mask (NAKMsk)"]
    #[inline(always)]
    pub fn nakmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NYET interrupt Mask (NYETMsk)"]
    #[inline(always)]
    pub fn nyetmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Transfer Completed Interrupt Mask (XferComplMsk)"]
    #[inline(always)]
    pub fn xfercomplmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Endpoint Disabled Interrupt Mask (EPDisbldMsk)"]
    #[inline(always)]
    pub fn epdisbldmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - AHB Error (AHBErrMsk)"]
    #[inline(always)]
    pub fn ahberrmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - SETUP Phase Done Mask (SetUPMsk) Applies to control endpoints only."]
    #[inline(always)]
    pub fn setupmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - OUT Token Received when Endpoint Disabled Mask (OUTTknEPdisMsk) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn outtknepdismsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Status Phase Received Mask (StsPhsRcvdMsk) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn stsphsrcvdmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Back-to-Back SETUP Packets Received Mask (Back2BackSETup) Applies to control OUT endpoints only."]
    #[inline(always)]
    pub fn back2backsetup(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - OUT Packet Error Mask (OutPktErrMsk)"]
    #[inline(always)]
    pub fn outpkterrmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - BNA interrupt Mask (BnaOutIntrMsk)"]
    #[inline(always)]
    pub fn bnaoutintrmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - Babble Error interrupt Mask (BbleErrMsk)"]
    #[inline(always)]
    pub fn bbleerrmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NAK interrupt Mask (NAKMsk)"]
    #[inline(always)]
    pub fn nakmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NYET interrupt Mask (NYETMsk)"]
    #[inline(always)]
    pub fn nyetmsk(&mut self) -> crate::BitWriter<'_, DOEPEACHMSK15_SPEC> {
        <crate::BitWriter<'_, DOEPEACHMSK15_SPEC>>::new(self, 14)
    }
}
#[doc = "`DOEPEACHMSK15` register"]
pub struct DOEPEACHMSK15_SPEC;
unsafe impl crate::RegisterSpec for DOEPEACHMSK15_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
