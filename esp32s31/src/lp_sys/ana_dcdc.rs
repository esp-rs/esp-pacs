#[doc = "Register `ANA_DCDC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_DCDC` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ramplevel_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ramp_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn dcm2enb_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn dcmlevel_dcdc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:7"]
    #[inline(always)]
    pub fn fsw_dcdc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ccm_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sstime_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pocpenb_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn enable_trx_mode_dcdc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ramplevel_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ramp_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn dcm2enb_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn dcmlevel_dcdc(&mut self) -> crate::FieldWriter<'_, ANA_DCDC_SPEC, 2> {
        <crate::FieldWriter<'_, ANA_DCDC_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bits 5:7"]
    #[inline(always)]
    pub fn fsw_dcdc(&mut self) -> crate::FieldWriter<'_, ANA_DCDC_SPEC, 3> {
        <crate::FieldWriter<'_, ANA_DCDC_SPEC, 3>>::new(self, 5)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ccm_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sstime_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pocpenb_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn enable_trx_mode_dcdc(&mut self) -> crate::BitWriter<'_, ANA_DCDC_SPEC> {
        <crate::BitWriter<'_, ANA_DCDC_SPEC>>::new(self, 11)
    }
}
#[doc = "`ANA_DCDC` register"]
pub struct ANA_DCDC_SPEC;
unsafe impl crate::RegisterSpec for ANA_DCDC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800;
}
