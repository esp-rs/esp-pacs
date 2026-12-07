#[doc = "Register `BLEADVTIM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEADVTIM` writer"]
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
    #[doc = "Bits 0:13 - Time in us between sent advertisement packets"]
    #[inline(always)]
    pub fn advint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - Time in us between sent advertisement packets"]
    #[inline(always)]
    pub fn advint(&mut self) -> crate::FieldWriter<'_, BLEADVTIM_SPEC, 14, u16> {
        <crate::FieldWriter<'_, BLEADVTIM_SPEC, 14, u16>>::new(self, 0)
    }
}
#[doc = "`BLEADVTIM` register"]
pub struct BLEADVTIM_SPEC;
unsafe impl crate::RegisterSpec for BLEADVTIM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
