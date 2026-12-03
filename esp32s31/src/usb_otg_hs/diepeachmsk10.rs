#[doc = "Register `DIEPEACHMSK10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIEPEACHMSK10` writer"]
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
    #[doc = "Bit 2 - AHB Error Mask (AHBErrMsk)"]
    #[inline(always)]
    pub fn ahberrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Timeout Condition Mask (TimeOUTMsk) (Non-isochronous endpoints)"]
    #[inline(always)]
    pub fn timeoutmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - IN Token Received When TxFIFO Empty Mask(INTknTXFEmpMsk)"]
    #[inline(always)]
    pub fn intkntxfempmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IN Token received with EP Mismatch Mask (INTknEPMisMsk)"]
    #[inline(always)]
    pub fn intknepmismsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IN Endpoint NAK Effective Mask (INEPNakEffMsk)"]
    #[inline(always)]
    pub fn inepnakeffmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Fifo Underrun Mask (TxfifoUndrnMsk)"]
    #[inline(always)]
    pub fn txfifoundrnmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - BNA interrupt Mask (BNAInIntrMsk)"]
    #[inline(always)]
    pub fn bnainintrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 13 - NAK interrupt Mask (NAKMsk)"]
    #[inline(always)]
    pub fn nakmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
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
    pub fn xfercomplmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Endpoint Disabled Interrupt Mask (EPDisbldMsk)"]
    #[inline(always)]
    pub fn epdisbldmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - AHB Error Mask (AHBErrMsk)"]
    #[inline(always)]
    pub fn ahberrmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Timeout Condition Mask (TimeOUTMsk) (Non-isochronous endpoints)"]
    #[inline(always)]
    pub fn timeoutmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - IN Token Received When TxFIFO Empty Mask(INTknTXFEmpMsk)"]
    #[inline(always)]
    pub fn intkntxfempmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - IN Token received with EP Mismatch Mask (INTknEPMisMsk)"]
    #[inline(always)]
    pub fn intknepmismsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - IN Endpoint NAK Effective Mask (INEPNakEffMsk)"]
    #[inline(always)]
    pub fn inepnakeffmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - Fifo Underrun Mask (TxfifoUndrnMsk)"]
    #[inline(always)]
    pub fn txfifoundrnmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - BNA interrupt Mask (BNAInIntrMsk)"]
    #[inline(always)]
    pub fn bnainintrmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 13 - NAK interrupt Mask (NAKMsk)"]
    #[inline(always)]
    pub fn nakmsk(&mut self) -> crate::BitWriter<'_, DIEPEACHMSK10_SPEC> {
        <crate::BitWriter<'_, DIEPEACHMSK10_SPEC>>::new(self, 13)
    }
}
#[doc = "`DIEPEACHMSK10` register"]
pub struct DIEPEACHMSK10_SPEC;
unsafe impl crate::RegisterSpec for DIEPEACHMSK10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
