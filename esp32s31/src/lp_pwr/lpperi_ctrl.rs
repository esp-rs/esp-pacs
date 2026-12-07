#[doc = "Register `LPPERI_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPPERI_CTRL` writer"]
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
    #[doc = "Bit 0 - 1: software wake lpperi"]
    #[inline(always)]
    pub fn lpperi_sw_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1: software wake lpperi"]
    #[inline(always)]
    pub fn lpperi_sw_force_on(&mut self) -> crate::BitWriter<'_, LPPERI_CTRL_SPEC> {
        <crate::BitWriter<'_, LPPERI_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - software req pulse for following mode register"]
    #[inline(always)]
    pub fn lpperi_sw_req(&mut self) -> crate::BitWriter<'_, LPPERI_CTRL_SPEC> {
        <crate::BitWriter<'_, LPPERI_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`LPPERI_CTRL` register"]
pub struct LPPERI_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LPPERI_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
