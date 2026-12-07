#[doc = "Register `TRACEMEM_MUX_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TRACEMEM_MUX_MODE` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tracemem_mux_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tracemem_mux_mode(&mut self) -> crate::FieldWriter<'_, TRACEMEM_MUX_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, TRACEMEM_MUX_MODE_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`TRACEMEM_MUX_MODE` register"]
pub struct TRACEMEM_MUX_MODE_SPEC;
unsafe impl crate::RegisterSpec for TRACEMEM_MUX_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
