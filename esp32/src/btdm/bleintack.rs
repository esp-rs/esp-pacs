#[doc = "Register `BLEINTACK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEINTACK` writer"]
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
    #[doc = "Bit 0 - 625μs base time reference interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn cscntintack(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Packet RX interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn rxintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Sleep mode interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn slpintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - End of event interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn eventintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Encryption engine interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn cryptintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Error interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn errorintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Gross target timer interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn grosstgtimintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Fine target timer interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn finetgtimintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn eventapfaintack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Software triggered interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn swintack(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 625μs base time reference interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn cscntintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Packet RX interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn rxintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Sleep mode interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn slpintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - End of event interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn eventintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Encryption engine interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn cryptintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Error interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn errorintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Gross target timer interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn grosstgtimintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Fine target timer interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn finetgtimintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn eventapfaintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Software triggered interrupt acknowledgment bit"]
    #[inline(always)]
    pub fn swintack(&mut self) -> crate::BitWriter<'_, BLEINTACK_SPEC> {
        <crate::BitWriter<'_, BLEINTACK_SPEC>>::new(self, 9)
    }
}
#[doc = "`BLEINTACK` register"]
pub struct BLEINTACK_SPEC;
unsafe impl crate::RegisterSpec for BLEINTACK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
