#[doc = "Register `SAR_MEAS_WAIT2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS_WAIT2` writer"]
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
    pub fn force_xpd_sar_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sar_amp_wait3(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn force_xpd_amp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn force_xpd_sar(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:27"]
    #[inline(always)]
    pub fn sar2_rstb_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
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
    pub fn force_xpd_sar_sw(&mut self) -> crate::BitWriter<'_, SAR_MEAS_WAIT2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_WAIT2_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sar_amp_wait3(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn force_xpd_amp(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn force_xpd_sar(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:27"]
    #[inline(always)]
    pub fn sar2_rstb_wait(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_MEAS_WAIT2_SPEC, 8>>::new(self, 20)
    }
}
#[doc = "`SAR_MEAS_WAIT2` register"]
pub struct SAR_MEAS_WAIT2_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS_WAIT2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0020_000a;
}
