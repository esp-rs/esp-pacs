#[doc = "Register `HOST_BIST_CTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_BIST_CTL` writer"]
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
    #[doc = "Bit 0 - bistok"]
    #[inline(always)]
    pub fn bistok(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - biston"]
    #[inline(always)]
    pub fn biston(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - biston"]
    #[inline(always)]
    pub fn biston(&mut self) -> crate::BitWriter<'_, HOST_BIST_CTL_SPEC> {
        <crate::BitWriter<'_, HOST_BIST_CTL_SPEC>>::new(self, 1)
    }
}
#[doc = "`HOST_BIST_CTL` register"]
pub struct HOST_BIST_CTL_SPEC;
unsafe impl crate::RegisterSpec for HOST_BIST_CTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
