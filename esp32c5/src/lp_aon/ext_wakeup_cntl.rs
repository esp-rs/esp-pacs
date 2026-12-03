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
    #[doc = "Bits 0:7 - get external wakeup status bitmap"]
    #[inline(always)]
    pub fn ext_wakeup_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 15:22 - enable io0~7 bit map use to external wakeup 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0xff) as u8)
    }
    #[doc = "Bits 23:30 - select external wakeup io level 1: io high level wakeup 0: io low level wakeup"]
    #[inline(always)]
    pub fn ext_wakeup_lv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
    }
    #[doc = "Bit 31 - enable external filter or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_filter(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 14 - clear external wakeup status 1: clear 0: no operation"]
    #[inline(always)]
    pub fn ext_wakeup_status_clr(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CNTL_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CNTL_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:22 - enable io0~7 bit map use to external wakeup 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 8>>::new(self, 15)
    }
    #[doc = "Bits 23:30 - select external wakeup io level 1: io high level wakeup 0: io low level wakeup"]
    #[inline(always)]
    pub fn ext_wakeup_lv(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, EXT_WAKEUP_CNTL_SPEC, 8>>::new(self, 23)
    }
    #[doc = "Bit 31 - enable external filter or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_filter(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CNTL_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CNTL_SPEC>>::new(self, 31)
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
