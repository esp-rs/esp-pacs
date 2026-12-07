#[doc = "Register `CALI2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CALI2` writer"]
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
    #[doc = "Bits 0:8 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_wait_pwr_good(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 15:30 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_slp_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0xffff) as u16)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_timer_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:8 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_wait_pwr_good(&mut self) -> crate::FieldWriter<'_, CALI2_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CALI2_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 15:30 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_slp_val(&mut self) -> crate::FieldWriter<'_, CALI2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CALI2_SPEC, 16, u16>>::new(self, 15)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cali_div_timer_en(&mut self) -> crate::BitWriter<'_, CALI2_SPEC> {
        <crate::BitWriter<'_, CALI2_SPEC>>::new(self, 31)
    }
}
#[doc = "`CALI2` register"]
pub struct CALI2_SPEC;
unsafe impl crate::RegisterSpec for CALI2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80ff;
}
