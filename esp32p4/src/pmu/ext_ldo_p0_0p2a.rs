#[doc = "Register `EXT_LDO_P0_0P2A` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_LDO_P0_0P2A` writer"]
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
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn _0p2a_force_tieh_sel_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn _0p2a_xpd_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:11 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_sel_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_pos_en_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_neg_en_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:22 - need_des"]
    #[inline(always)]
    pub fn _0p2a_target1_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0xff) as u8)
    }
    #[doc = "Bits 23:30 - need_des"]
    #[inline(always)]
    pub fn _0p2a_target0_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn _0p2a_ldo_cnt_prescaler_sel_0(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn _0p2a_cnt_clr_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn _0p2a_force_tieh_sel_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn _0p2a_xpd_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:11 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_sel_0(&mut self) -> crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_pos_en_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_neg_en_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn _0p2a_tieh_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:22 - need_des"]
    #[inline(always)]
    pub fn _0p2a_target1_0(&mut self) -> crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 8> {
        <crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 8>>::new(self, 15)
    }
    #[doc = "Bits 23:30 - need_des"]
    #[inline(always)]
    pub fn _0p2a_target0_0(&mut self) -> crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 8> {
        <crate::FieldWriter<'_, EXT_LDO_P0_0P2A_SPEC, 8>>::new(self, 23)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn _0p2a_ldo_cnt_prescaler_sel_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P2A_SPEC>>::new(self, 31)
    }
}
#[doc = "`EXT_LDO_P0_0P2A` register"]
pub struct EXT_LDO_P0_0P2A_SPEC;
unsafe impl crate::RegisterSpec for EXT_LDO_P0_0P2A_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4020_0000;
}
