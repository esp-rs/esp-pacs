#[doc = "Register `OUT_CONF0_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CONF0_CH%s` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable automatic outlink-writeback when all the data pointed by outlink descriptor has been received."]
    #[inline(always)]
    pub fn out_auto_wrback_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - EOF flag generation mode when receiving data. 1: EOF flag for Tx channel 0 is generated when data need to read has been popped from FIFO in DMA"]
    #[inline(always)]
    pub fn out_eof_mode_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to 1 to enable INCR burst transfer for Tx channel 0 reading link descriptor when accessing internal SRAM."]
    #[inline(always)]
    pub fn outdscr_burst_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - When access address space is ecc/aes area, this bit should be set to 1. In this case, the start address of square should be 16-bit aligned. The width of square multiply byte number of one pixel should be 16-bit aligned."]
    #[inline(always)]
    pub fn out_ecc_aes_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn out_check_owner_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reserved"]
    #[inline(always)]
    pub fn out_loop_test_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:8 - Block size of Tx channel 0. 0: single 1: 16 bytes 2: 32 bytes 3: 64 bytes 4: 128 bytes"]
    #[inline(always)]
    pub fn out_mem_burst_length_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:10 - Sel TX macro-block size 0: 8pixel*8pixel 1: 8pixel*16pixel 2: 16pixel*16pixel 3: no macro-block , only useful in mode 1 of the link descriptor"]
    #[inline(always)]
    pub fn out_macro_block_size_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Set this bit to 1 to obtain descriptor from IP port"]
    #[inline(always)]
    pub fn out_dscr_port_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to 1 to make sure AXI read data don't cross the address boundary which define by mem_burst_length"]
    #[inline(always)]
    pub fn out_page_bound_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 16 - Enable TX channel 0 macro block reorder when set to 1, only channel0 have this selection"]
    #[inline(always)]
    pub fn out_reorder_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Write 1 then write 0 to this bit to reset TX channel"]
    #[inline(always)]
    pub fn out_rst_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Write 1 before reset and write 0 after reset"]
    #[inline(always)]
    pub fn out_cmd_disable_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to 1 to disable arbiter optimum weight function."]
    #[inline(always)]
    pub fn out_arb_weight_opt_dis_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable automatic outlink-writeback when all the data pointed by outlink descriptor has been received."]
    #[inline(always)]
    pub fn out_auto_wrback_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - EOF flag generation mode when receiving data. 1: EOF flag for Tx channel 0 is generated when data need to read has been popped from FIFO in DMA"]
    #[inline(always)]
    pub fn out_eof_mode_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to 1 to enable INCR burst transfer for Tx channel 0 reading link descriptor when accessing internal SRAM."]
    #[inline(always)]
    pub fn outdscr_burst_en_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - When access address space is ecc/aes area, this bit should be set to 1. In this case, the start address of square should be 16-bit aligned. The width of square multiply byte number of one pixel should be 16-bit aligned."]
    #[inline(always)]
    pub fn out_ecc_aes_en_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn out_check_owner_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - reserved"]
    #[inline(always)]
    pub fn out_loop_test_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:8 - Block size of Tx channel 0. 0: single 1: 16 bytes 2: 32 bytes 3: 64 bytes 4: 128 bytes"]
    #[inline(always)]
    pub fn out_mem_burst_length_ch(&mut self) -> crate::FieldWriter<'_, OUT_CONF0_CH_SPEC, 3> {
        <crate::FieldWriter<'_, OUT_CONF0_CH_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:10 - Sel TX macro-block size 0: 8pixel*8pixel 1: 8pixel*16pixel 2: 16pixel*16pixel 3: no macro-block , only useful in mode 1 of the link descriptor"]
    #[inline(always)]
    pub fn out_macro_block_size_ch(&mut self) -> crate::FieldWriter<'_, OUT_CONF0_CH_SPEC, 2> {
        <crate::FieldWriter<'_, OUT_CONF0_CH_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - Set this bit to 1 to obtain descriptor from IP port"]
    #[inline(always)]
    pub fn out_dscr_port_en_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to 1 to make sure AXI read data don't cross the address boundary which define by mem_burst_length"]
    #[inline(always)]
    pub fn out_page_bound_en_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 16 - Enable TX channel 0 macro block reorder when set to 1, only channel0 have this selection"]
    #[inline(always)]
    pub fn out_reorder_en_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 24 - Write 1 then write 0 to this bit to reset TX channel"]
    #[inline(always)]
    pub fn out_rst_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Write 1 before reset and write 0 after reset"]
    #[inline(always)]
    pub fn out_cmd_disable_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to 1 to disable arbiter optimum weight function."]
    #[inline(always)]
    pub fn out_arb_weight_opt_dis_ch(&mut self) -> crate::BitWriter<'_, OUT_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_CH_SPEC>>::new(self, 26)
    }
}
#[doc = "`OUT_CONF0_CH%s` register"]
pub struct OUT_CONF0_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_CONF0_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
