#[doc = "Register `EXT_WAKEUP_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP_SEL` writer"]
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
    #[doc = "Bits 0:20 - need_des"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:20 - need_des"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP_SEL_SPEC, 21, u32> {
        <crate::FieldWriter<'_, EXT_WAKEUP_SEL_SPEC, 21, u32>>::new(self, 0)
    }
}
#[doc = "`EXT_WAKEUP_SEL` register"]
pub struct EXT_WAKEUP_SEL_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
