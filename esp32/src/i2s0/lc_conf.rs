#[doc = "Register `LC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LC_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: Generate out-EOF when DMA pushes all data to FIFO."]
    Push = 0,
    #[doc = "1: Generate out-EOF when DMA pops all data from FIFO."]
    Pop  = 1,
}
impl From<OUT_EOF_MODE> for bool {
    #[inline(always)]
    fn from(variant: OUT_EOF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUT_EOF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_EOF_MODE {
        match self.bits {
            false => OUT_EOF_MODE::Push,
            true => OUT_EOF_MODE::Pop,
        }
    }
    #[doc = "Generate out-EOF when DMA pushes all data to FIFO."]
    #[inline(always)]
    pub fn is_push(&self) -> bool {
        *self == OUT_EOF_MODE::Push
    }
    #[doc = "Generate out-EOF when DMA pops all data from FIFO."]
    #[inline(always)]
    pub fn is_pop(&self) -> bool {
        *self == OUT_EOF_MODE::Pop
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate out-EOF when DMA pushes all data to FIFO."]
    #[inline(always)]
    pub fn push(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::Push)
    }
    #[doc = "Generate out-EOF when DMA pops all data from FIFO."]
    #[inline(always)]
    pub fn pop(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::Pop)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn out_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn out_data_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn check_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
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
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn out_no_restart_clr(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, LC_CONF_SPEC, OUT_EOF_MODE>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn out_data_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn check_owner(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 13)
    }
}
#[doc = "`LC_CONF` register"]
pub struct LC_CONF_SPEC;
unsafe impl crate::RegisterSpec for LC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
