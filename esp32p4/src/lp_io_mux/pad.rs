#[doc = "Register `PAD%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD%s` writer"]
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1:use LP GPIO,0: use digital GPIO"]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - function sel"]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - 1: enable sleep mode during sleep,0: no sleep mode"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - input enable in sleep mode"]
    #[inline(always)]
    pub fn slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - output enable in sleep mode"]
    #[inline(always)]
    pub fn slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - input enable in work mode"]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, PAD_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1:use LP GPIO,0: use digital GPIO"]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - function sel"]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, PAD_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bit 7 - 1: enable sleep mode during sleep,0: no sleep mode"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - input enable in sleep mode"]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - output enable in sleep mode"]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - input enable in work mode"]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn filter_en(&mut self) -> crate::BitWriter<'_, PAD_SPEC> {
        <crate::BitWriter<'_, PAD_SPEC>>::new(self, 11)
    }
}
#[doc = "`PAD%s` register"]
pub struct PAD_SPEC;
unsafe impl crate::RegisterSpec for PAD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
