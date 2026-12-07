#[doc = "Register `HCINTMSK14` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCINTMSK14` writer"]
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
    #[doc = "Bit 0 - Transfer Completed Mask (XferComplMsk)"]
    #[inline(always)]
    pub fn xfercomplmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Channel Halted Mask (ChHltdMsk)"]
    #[inline(always)]
    pub fn chhltdmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - AHB Error Mask (AHBErrMsk) In scatter/gather DMA mode for host, interrupts are not generated due to the corresponding bits set in HCINTn."]
    #[inline(always)]
    pub fn ahberrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 11 - BNA (Buffer Not Available) Interrupt mask register (BNAIntrMsk) This bit is valid only when Scatter/Gather DMA mode is enabled."]
    #[inline(always)]
    pub fn bnaintrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - Descriptor List rollover interrupt Mask register(DESC_LST_ROLLIntrMsk) This bit is valid only when Scatter/Gather DMA mode is enabled."]
    #[inline(always)]
    pub fn desc_lst_rollintrmsk(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Transfer Completed Mask (XferComplMsk)"]
    #[inline(always)]
    pub fn xfercomplmsk(&mut self) -> crate::BitWriter<'_, HCINTMSK14_SPEC> {
        <crate::BitWriter<'_, HCINTMSK14_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Channel Halted Mask (ChHltdMsk)"]
    #[inline(always)]
    pub fn chhltdmsk(&mut self) -> crate::BitWriter<'_, HCINTMSK14_SPEC> {
        <crate::BitWriter<'_, HCINTMSK14_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - AHB Error Mask (AHBErrMsk) In scatter/gather DMA mode for host, interrupts are not generated due to the corresponding bits set in HCINTn."]
    #[inline(always)]
    pub fn ahberrmsk(&mut self) -> crate::BitWriter<'_, HCINTMSK14_SPEC> {
        <crate::BitWriter<'_, HCINTMSK14_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 11 - BNA (Buffer Not Available) Interrupt mask register (BNAIntrMsk) This bit is valid only when Scatter/Gather DMA mode is enabled."]
    #[inline(always)]
    pub fn bnaintrmsk(&mut self) -> crate::BitWriter<'_, HCINTMSK14_SPEC> {
        <crate::BitWriter<'_, HCINTMSK14_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - Descriptor List rollover interrupt Mask register(DESC_LST_ROLLIntrMsk) This bit is valid only when Scatter/Gather DMA mode is enabled."]
    #[inline(always)]
    pub fn desc_lst_rollintrmsk(&mut self) -> crate::BitWriter<'_, HCINTMSK14_SPEC> {
        <crate::BitWriter<'_, HCINTMSK14_SPEC>>::new(self, 13)
    }
}
#[doc = "`HCINTMSK14` register"]
pub struct HCINTMSK14_SPEC;
unsafe impl crate::RegisterSpec for HCINTMSK14_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
