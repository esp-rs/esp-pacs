#[doc = "Register `DT%s_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DT%s_CFG` writer"]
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
    #[doc = "Bits 0:3 - Configures update method for FED (Falling edge delay) active register.\\\\0: Immediate\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn db_fed_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Configures update method for RED (rising edge delay) active register.\\\\0: Immediate\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn db_red_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Configures S8 in table, dual-edge B mode.\\\\0: fed/red take effect on different path separately\\\\1: fed/red take effect on B path, A out is in bypass or dulpB mode"]
    #[inline(always)]
    pub fn db_deb_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures S6 in table."]
    #[inline(always)]
    pub fn db_a_outswap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures S7 in table."]
    #[inline(always)]
    pub fn db_b_outswap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures S4 in table."]
    #[inline(always)]
    pub fn db_red_insel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures S5 in table."]
    #[inline(always)]
    pub fn db_fed_insel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures S2 in table."]
    #[inline(always)]
    pub fn db_red_outinvert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures S3 in table."]
    #[inline(always)]
    pub fn db_fed_outinvert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures S1 in table."]
    #[inline(always)]
    pub fn db_a_outbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures S0 in table."]
    #[inline(always)]
    pub fn db_b_outbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures dead time generator %s clock selection.\\\\0: PWM_clk\\\\1: PT_clk"]
    #[inline(always)]
    pub fn db_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures update method for FED (Falling edge delay) active register.\\\\0: Immediate\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn db_fed_upmethod(&mut self) -> crate::FieldWriter<'_, DT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DT_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Configures update method for RED (rising edge delay) active register.\\\\0: Immediate\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn db_red_upmethod(&mut self) -> crate::FieldWriter<'_, DT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DT_CFG_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - Configures S8 in table, dual-edge B mode.\\\\0: fed/red take effect on different path separately\\\\1: fed/red take effect on B path, A out is in bypass or dulpB mode"]
    #[inline(always)]
    pub fn db_deb_mode(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures S6 in table."]
    #[inline(always)]
    pub fn db_a_outswap(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures S7 in table."]
    #[inline(always)]
    pub fn db_b_outswap(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures S4 in table."]
    #[inline(always)]
    pub fn db_red_insel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures S5 in table."]
    #[inline(always)]
    pub fn db_fed_insel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures S2 in table."]
    #[inline(always)]
    pub fn db_red_outinvert(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures S3 in table."]
    #[inline(always)]
    pub fn db_fed_outinvert(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures S1 in table."]
    #[inline(always)]
    pub fn db_a_outbypass(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures S0 in table."]
    #[inline(always)]
    pub fn db_b_outbypass(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures dead time generator %s clock selection.\\\\0: PWM_clk\\\\1: PT_clk"]
    #[inline(always)]
    pub fn db_clk_sel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 17)
    }
}
#[doc = "`DT%s_CFG` register"]
pub struct DT_CFG_SPEC;
unsafe impl crate::RegisterSpec for DT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_8000;
}
