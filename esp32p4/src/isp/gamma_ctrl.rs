#[doc = "Register `GAMMA_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GAMMA_CTRL` writer"]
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
    #[doc = "Bit 0 - Indicates that gamma register configuration is complete"]
    #[inline(always)]
    pub fn gamma_update(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures enable of last b segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_b_last_correct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures enable of last g segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_g_last_correct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - this bit configures enable of last r segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_r_last_correct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Indicates that gamma register configuration is complete"]
    #[inline(always)]
    pub fn gamma_update(&mut self) -> crate::BitWriter<'_, GAMMA_CTRL_SPEC> {
        <crate::BitWriter<'_, GAMMA_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures enable of last b segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_b_last_correct(&mut self) -> crate::BitWriter<'_, GAMMA_CTRL_SPEC> {
        <crate::BitWriter<'_, GAMMA_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures enable of last g segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_g_last_correct(&mut self) -> crate::BitWriter<'_, GAMMA_CTRL_SPEC> {
        <crate::BitWriter<'_, GAMMA_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - this bit configures enable of last r segment correcction. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn gamma_r_last_correct(&mut self) -> crate::BitWriter<'_, GAMMA_CTRL_SPEC> {
        <crate::BitWriter<'_, GAMMA_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`GAMMA_CTRL` register"]
pub struct GAMMA_CTRL_SPEC;
unsafe impl crate::RegisterSpec for GAMMA_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0e;
}
