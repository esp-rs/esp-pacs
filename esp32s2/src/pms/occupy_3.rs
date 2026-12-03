#[doc = "Register `OCCUPY_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OCCUPY_3` writer"]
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
    #[doc = "Bits 0:17 - Configure one block of SRAM Block 4-21 is used as trace memory."]
    #[inline(always)]
    pub fn occupy_pro_trace(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:17 - Configure one block of SRAM Block 4-21 is used as trace memory."]
    #[inline(always)]
    pub fn occupy_pro_trace(&mut self) -> crate::FieldWriter<'_, OCCUPY_3_SPEC, 18, u32> {
        <crate::FieldWriter<'_, OCCUPY_3_SPEC, 18, u32>>::new(self, 0)
    }
}
#[doc = "`OCCUPY_3` register"]
pub struct OCCUPY_3_SPEC;
unsafe impl crate::RegisterSpec for OCCUPY_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
