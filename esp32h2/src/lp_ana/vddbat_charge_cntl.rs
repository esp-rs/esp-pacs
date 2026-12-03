#[doc = "Register `VDDBAT_CHARGE_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VDDBAT_CHARGE_CNTL` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_undervoltage_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_charger(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_upvoltage_target(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_undervoltage_target(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_charger(&mut self) -> crate::BitWriter<'_, VDDBAT_CHARGE_CNTL_SPEC> {
        <crate::BitWriter<'_, VDDBAT_CHARGE_CNTL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_cnt_clr(&mut self) -> crate::BitWriter<'_, VDDBAT_CHARGE_CNTL_SPEC> {
        <crate::BitWriter<'_, VDDBAT_CHARGE_CNTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_upvoltage_target(
        &mut self,
    ) -> crate::FieldWriter<'_, VDDBAT_CHARGE_CNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, VDDBAT_CHARGE_CNTL_SPEC, 10, u16>>::new(self, 12)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn vddbat_charge_undervoltage_target(
        &mut self,
    ) -> crate::FieldWriter<'_, VDDBAT_CHARGE_CNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, VDDBAT_CHARGE_CNTL_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`VDDBAT_CHARGE_CNTL` register"]
pub struct VDDBAT_CHARGE_CNTL_SPEC;
unsafe impl crate::RegisterSpec for VDDBAT_CHARGE_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffc0_0000;
}
