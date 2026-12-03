#[doc = "Register `BITSCRAMBLER_PERI_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BITSCRAMBLER_PERI_SEL` writer"]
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
    #[doc = "Bits 0:3 - select peri that will be connected to bitscrambler,dir : receive data from bs"]
    #[inline(always)]
    pub fn bitscrambler_rx_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - select peri that will be connected to bitscrambler,dir : transfer data to peri"]
    #[inline(always)]
    pub fn bitscrambler_tx_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - select peri that will be connected to bitscrambler,dir : receive data from bs"]
    #[inline(always)]
    pub fn bitscrambler_rx_sel(&mut self) -> crate::FieldWriter<'_, BITSCRAMBLER_PERI_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, BITSCRAMBLER_PERI_SEL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - select peri that will be connected to bitscrambler,dir : transfer data to peri"]
    #[inline(always)]
    pub fn bitscrambler_tx_sel(&mut self) -> crate::FieldWriter<'_, BITSCRAMBLER_PERI_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, BITSCRAMBLER_PERI_SEL_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`BITSCRAMBLER_PERI_SEL` register"]
pub struct BITSCRAMBLER_PERI_SEL_SPEC;
unsafe impl crate::RegisterSpec for BITSCRAMBLER_PERI_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
