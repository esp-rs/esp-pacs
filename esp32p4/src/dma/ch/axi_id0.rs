#[doc = "Register `AXI_ID0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AXI_ID0` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_axi_read_id_suffix(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_axi_write_id_suffix(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_axi_read_id_suffix(&mut self) -> crate::BitWriter<'_, AXI_ID0_SPEC> {
        <crate::BitWriter<'_, AXI_ID0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_axi_write_id_suffix(&mut self) -> crate::BitWriter<'_, AXI_ID0_SPEC> {
        <crate::BitWriter<'_, AXI_ID0_SPEC>>::new(self, 16)
    }
}
#[doc = "`AXI_ID0` register"]
pub struct AXI_ID0_SPEC;
unsafe impl crate::RegisterSpec for AXI_ID0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
