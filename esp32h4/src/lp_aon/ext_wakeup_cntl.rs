#[doc = "Register `EXT_WAKEUP_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP_CNTL` writer"]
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
    #[doc = "Bits 0:15 - enable io0~15 bit map use to external wakeup 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - select external wakeup io level 1: io high level wakeup 0: io low level wakeup"]
    #[inline(always)]
    pub fn ext_wakeup_lv(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - enable io0~15 bit map use to external wakeup 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - select external wakeup io level 1: io high level wakeup 0: io low level wakeup"]
    #[inline(always)]
    pub fn ext_wakeup_lv(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`EXT_WAKEUP_CNTL` register"]
pub struct EXT_WAKEUP_CNTL_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
