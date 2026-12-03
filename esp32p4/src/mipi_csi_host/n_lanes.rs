#[doc = "Register `N_LANES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `N_LANES` writer"]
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
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn n_lanes(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn n_lanes(&mut self) -> crate::FieldWriter<'_, N_LANES_SPEC, 3> {
        <crate::FieldWriter<'_, N_LANES_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`N_LANES` register"]
pub struct N_LANES_SPEC;
unsafe impl crate::RegisterSpec for N_LANES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
