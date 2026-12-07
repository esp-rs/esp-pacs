#[doc = "Register `DPC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPC_CONF` writer"]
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
    #[doc = "Bits 0:7 - this bit configures the threshold to detect black img in check mode, or the low threshold(use 8 bit 0~255) in dyn method 0, or the low threshold factor (use 5 bit 10000-> 16/16, 00001->1/16, 0/16~16/16) in dyn method 1"]
    #[inline(always)]
    pub fn dpc_threshold_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this bit configures the threshold to detect white img in check mode, or the high threshold(use 8 bit 0~255) in dyn method 0, or the high threshold factor (use 5 bit 10000-> 16/16, 00001->1/16, 0/16~16/16) in dyn method 1"]
    #[inline(always)]
    pub fn dpc_threshold_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:21 - this field configures the dynamic correction method 1 dark factor"]
    #[inline(always)]
    pub fn dpc_factor_dark(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bits 22:27 - this field configures the dynamic correction method 1 bright factor"]
    #[inline(always)]
    pub fn dpc_factor_brig(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this bit configures the threshold to detect black img in check mode, or the low threshold(use 8 bit 0~255) in dyn method 0, or the low threshold factor (use 5 bit 10000-> 16/16, 00001->1/16, 0/16~16/16) in dyn method 1"]
    #[inline(always)]
    pub fn dpc_threshold_l(&mut self) -> crate::FieldWriter<'_, DPC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, DPC_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this bit configures the threshold to detect white img in check mode, or the high threshold(use 8 bit 0~255) in dyn method 0, or the high threshold factor (use 5 bit 10000-> 16/16, 00001->1/16, 0/16~16/16) in dyn method 1"]
    #[inline(always)]
    pub fn dpc_threshold_h(&mut self) -> crate::FieldWriter<'_, DPC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, DPC_CONF_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:21 - this field configures the dynamic correction method 1 dark factor"]
    #[inline(always)]
    pub fn dpc_factor_dark(&mut self) -> crate::FieldWriter<'_, DPC_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, DPC_CONF_SPEC, 6>>::new(self, 16)
    }
    #[doc = "Bits 22:27 - this field configures the dynamic correction method 1 bright factor"]
    #[inline(always)]
    pub fn dpc_factor_brig(&mut self) -> crate::FieldWriter<'_, DPC_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, DPC_CONF_SPEC, 6>>::new(self, 22)
    }
}
#[doc = "`DPC_CONF` register"]
pub struct DPC_CONF_SPEC;
unsafe impl crate::RegisterSpec for DPC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0410_3030;
}
