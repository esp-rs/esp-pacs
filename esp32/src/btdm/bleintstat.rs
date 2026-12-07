#[doc = "Register `BLEINTSTAT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEINTSTAT` writer"]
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
    #[doc = "Bit 0 - Masked 625μs base time reference interrupt status"]
    #[inline(always)]
    pub fn cscntintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Masked packet RX interrupt status"]
    #[inline(always)]
    pub fn rxintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Masked sleep mode interrupt status"]
    #[inline(always)]
    pub fn slpintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Masked end of event interrupt status"]
    #[inline(always)]
    pub fn eventintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Masked encryption engine interrupt status"]
    #[inline(always)]
    pub fn cryptintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Masked error interrupt status"]
    #[inline(always)]
    pub fn errorintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Masked gross target timer interrupt status"]
    #[inline(always)]
    pub fn grosstgtimintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Masked fine target timer interrupt status"]
    #[inline(always)]
    pub fn finetgtimintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Masked end of event/anticipated pre-fetch abort interrupt status"]
    #[inline(always)]
    pub fn eventapfaintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Masked software triggered interrupt status"]
    #[inline(always)]
    pub fn swintstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Masked 625μs base time reference interrupt status"]
    #[inline(always)]
    pub fn cscntintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Masked packet RX interrupt status"]
    #[inline(always)]
    pub fn rxintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Masked sleep mode interrupt status"]
    #[inline(always)]
    pub fn slpintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Masked end of event interrupt status"]
    #[inline(always)]
    pub fn eventintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Masked encryption engine interrupt status"]
    #[inline(always)]
    pub fn cryptintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Masked error interrupt status"]
    #[inline(always)]
    pub fn errorintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Masked gross target timer interrupt status"]
    #[inline(always)]
    pub fn grosstgtimintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Masked fine target timer interrupt status"]
    #[inline(always)]
    pub fn finetgtimintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Masked end of event/anticipated pre-fetch abort interrupt status"]
    #[inline(always)]
    pub fn eventapfaintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Masked software triggered interrupt status"]
    #[inline(always)]
    pub fn swintstat(&mut self) -> crate::BitWriter<'_, BLEINTSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTSTAT_SPEC>>::new(self, 9)
    }
}
#[doc = "`BLEINTSTAT` register"]
pub struct BLEINTSTAT_SPEC;
unsafe impl crate::RegisterSpec for BLEINTSTAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
