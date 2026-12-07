#[doc = "Register `RND_ECO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RND_ECO` writer"]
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
    #[doc = "Bit 0 - Only reserved for ECO."]
    #[inline(always)]
    pub fn redcy_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Only reserved for ECO."]
    #[inline(always)]
    pub fn redcy_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Only reserved for ECO."]
    #[inline(always)]
    pub fn redcy_ena(&mut self) -> crate::BitWriter<'_, RND_ECO_SPEC> {
        <crate::BitWriter<'_, RND_ECO_SPEC>>::new(self, 0)
    }
}
#[doc = "`RND_ECO` register"]
pub struct RND_ECO_SPEC;
unsafe impl crate::RegisterSpec for RND_ECO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
