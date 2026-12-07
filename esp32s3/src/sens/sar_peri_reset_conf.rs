#[doc = "Register `SAR_PERI_RESET_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_PERI_RESET_CONF` writer"]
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
    #[doc = "Bit 25 - enable ulp-riscv reset"]
    #[inline(always)]
    pub fn sar_cocpu_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved."]
    #[inline(always)]
    pub fn sar_rtc_i2c_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 29 - enbale saradc reset"]
    #[inline(always)]
    pub fn sar_tsens_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable io_mux reset"]
    #[inline(always)]
    pub fn sar_saradc_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 25 - enable ulp-riscv reset"]
    #[inline(always)]
    pub fn sar_cocpu_reset(&mut self) -> crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved."]
    #[inline(always)]
    pub fn sar_rtc_i2c_reset(&mut self) -> crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 29 - enbale saradc reset"]
    #[inline(always)]
    pub fn sar_tsens_reset(&mut self) -> crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - enable io_mux reset"]
    #[inline(always)]
    pub fn sar_saradc_reset(&mut self) -> crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_PERI_RESET_CONF_SPEC>>::new(self, 30)
    }
}
#[doc = "`SAR_PERI_RESET_CONF` register"]
pub struct SAR_PERI_RESET_CONF_SPEC;
unsafe impl crate::RegisterSpec for SAR_PERI_RESET_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
