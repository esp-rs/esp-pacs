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
#[doc = "DMA out EOF flag generation mode. 1: When DMA has popped all data from the FIFO. 0: When AHB has pushed all data to the FIFO.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: Generate EOF when AHB has pushed all data to FIFO."]
    OnPush = 0,
    #[doc = "1: Generate EOF when DMA has popped all data from FIFO."]
    OnPop  = 1,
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
            false => OUT_EOF_MODE::OnPush,
            true => OUT_EOF_MODE::OnPop,
        }
    }
    #[doc = "Generate EOF when AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn is_on_push(&self) -> bool {
        *self == OUT_EOF_MODE::OnPush
    }
    #[doc = "Generate EOF when DMA has popped all data from FIFO."]
    #[inline(always)]
    pub fn is_on_pop(&self) -> bool {
        *self == OUT_EOF_MODE::OnPop
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate EOF when AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn on_push(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPush)
    }
    #[doc = "Generate EOF when DMA has popped all data from FIFO."]
    #[inline(always)]
    pub fn on_pop(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPop)
    }
}
#[doc = "DMA access external memory block size. 0: 16 bytes. 1: 32 bytes. 2: 64 bytes. 3: reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EXT_MEM_BK_SIZE {
    #[doc = "0: 16-byte external memory block size."]
    Size16 = 0,
    #[doc = "1: 32-byte external memory block size."]
    Size32 = 1,
    #[doc = "2: 64-byte external memory block size."]
    Size64 = 2,
}
impl From<EXT_MEM_BK_SIZE> for u8 {
    #[inline(always)]
    fn from(variant: EXT_MEM_BK_SIZE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for EXT_MEM_BK_SIZE {
    type Ux = u8;
}
impl crate::IsEnum for EXT_MEM_BK_SIZE {}
impl crate::FieldReader<EXT_MEM_BK_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<EXT_MEM_BK_SIZE> {
        match self.bits {
            0 => Some(EXT_MEM_BK_SIZE::Size16),
            1 => Some(EXT_MEM_BK_SIZE::Size32),
            2 => Some(EXT_MEM_BK_SIZE::Size64),
            _ => None,
        }
    }
    #[doc = "16-byte external memory block size."]
    #[inline(always)]
    pub fn is_size16(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size16
    }
    #[doc = "32-byte external memory block size."]
    #[inline(always)]
    pub fn is_size32(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size32
    }
    #[doc = "64-byte external memory block size."]
    #[inline(always)]
    pub fn is_size64(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size64
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, EXT_MEM_BK_SIZE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-byte external memory block size."]
    #[inline(always)]
    pub fn size16(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size16)
    }
    #[doc = "32-byte external memory block size."]
    #[inline(always)]
    pub fn size32(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size32)
    }
    #[doc = "64-byte external memory block size."]
    #[inline(always)]
    pub fn size64(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size64)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to reset in-DMA FSM. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out-DMA FSM. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset AHB interface cmdFIFO of DMA. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset AHB interface of DMA. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to loop test inlink."]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to loop test outlink."]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable outlink-written-back automatically when out buffer is transmitted done."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn out_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - DMA out EOF flag generation mode. 1: When DMA has popped all data from the FIFO. 0: When AHB has pushed all data to the FIFO."]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - DMA outlink descriptor transfer mode configuration bit. 1: Prepare outlink descriptor with burst mode. 0: Prepare outlink descriptor with byte mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - DMA inlink descriptor transfer mode configuration bit. 1: Prepare inlink descriptor with burst mode. 0: Prepare inlink descriptor with byte mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Transmitter data transfer mode configuration bit. 1: Prepare out data with burst mode. 0: Prepare out data with byte mode."]
    #[inline(always)]
    pub fn out_data_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable check owner bit by hardware."]
    #[inline(always)]
    pub fn check_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved."]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15 - DMA access external memory block size. 0: 16 bytes. 1: 32 bytes. 2: 64 bytes. 3: reserved."]
    #[inline(always)]
    pub fn ext_mem_bk_size(&self) -> crate::FieldReader<EXT_MEM_BK_SIZE> {
        <crate::FieldReader<EXT_MEM_BK_SIZE>>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset in-DMA FSM. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out-DMA FSM. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset AHB interface cmdFIFO of DMA. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset AHB interface of DMA. Set this bit before the DMA configuration."]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to loop test inlink."]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to loop test outlink."]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable outlink-written-back automatically when out buffer is transmitted done."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn out_no_restart_clr(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - DMA out EOF flag generation mode. 1: When DMA has popped all data from the FIFO. 0: When AHB has pushed all data to the FIFO."]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, LC_CONF_SPEC, OUT_EOF_MODE>>::new(self, 8)
    }
    #[doc = "Bit 9 - DMA outlink descriptor transfer mode configuration bit. 1: Prepare outlink descriptor with burst mode. 0: Prepare outlink descriptor with byte mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - DMA inlink descriptor transfer mode configuration bit. 1: Prepare inlink descriptor with burst mode. 0: Prepare inlink descriptor with byte mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Transmitter data transfer mode configuration bit. 1: Prepare out data with burst mode. 0: Prepare out data with byte mode."]
    #[inline(always)]
    pub fn out_data_burst_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to enable check owner bit by hardware."]
    #[inline(always)]
    pub fn check_owner(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved."]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, LC_CONF_SPEC> {
        <crate::BitWriter<'_, LC_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:15 - DMA access external memory block size. 0: 16 bytes. 1: 32 bytes. 2: 64 bytes. 3: reserved."]
    #[inline(always)]
    pub fn ext_mem_bk_size(&mut self) -> crate::FieldWriter<'_, LC_CONF_SPEC, 2, EXT_MEM_BK_SIZE> {
        <crate::FieldWriter<'_, LC_CONF_SPEC, 2, EXT_MEM_BK_SIZE>>::new(self, 14)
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
