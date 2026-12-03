#[doc = "Register `DEVICE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEVICE_CTRL` writer"]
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
    #[doc = "Bit 1 - This bit is used to include I3C broadcast address(0x7E) for private transfer.(If I3C broadcast address is not include for the private transfer, In-Band Interrupts driven from Slaves may not win address arbitration. Hence IBIs will get delayed)"]
    #[inline(always)]
    pub fn reg_ba_include(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Transfer Start"]
    #[inline(always)]
    pub fn reg_trans_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_ibi_rstart_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_auto_dis_ibi_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn reg_dma_rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn reg_dma_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 0: rx high bit first, 1: rx low bit first"]
    #[inline(always)]
    pub fn reg_multi_slv_single_ccc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 0: rx low byte fist, 1: rx high byte first"]
    #[inline(always)]
    pub fn reg_rx_bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn reg_rx_byte_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - This bit is used to force scl_pullup_en"]
    #[inline(always)]
    pub fn reg_scl_pullup_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - This bit is used to force scl_oe"]
    #[inline(always)]
    pub fn reg_scl_oe_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn reg_sda_pp_rd_pullup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn reg_sda_rd_tbit_hlvl_pullup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn reg_sda_pp_wr_pullup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: read current real-time updated value 0: read latch data byte cnt value"]
    #[inline(always)]
    pub fn reg_data_byte_cnt_unlatch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - 1: dev characteristic and address table memory clk date force on . 0 : clock gating by rd/wr."]
    #[inline(always)]
    pub fn reg_mem_clk_force_on(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - This bit is used to include I3C broadcast address(0x7E) for private transfer.(If I3C broadcast address is not include for the private transfer, In-Band Interrupts driven from Slaves may not win address arbitration. Hence IBIs will get delayed)"]
    #[inline(always)]
    pub fn reg_ba_include(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Transfer Start"]
    #[inline(always)]
    pub fn reg_trans_start(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_clk_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_ibi_rstart_trans_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_auto_dis_ibi_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn reg_dma_rx_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn reg_dma_tx_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 0: rx high bit first, 1: rx low bit first"]
    #[inline(always)]
    pub fn reg_multi_slv_single_ccc_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 0: rx low byte fist, 1: rx high byte first"]
    #[inline(always)]
    pub fn reg_rx_bit_order(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn reg_rx_byte_order(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - This bit is used to force scl_pullup_en"]
    #[inline(always)]
    pub fn reg_scl_pullup_force_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - This bit is used to force scl_oe"]
    #[inline(always)]
    pub fn reg_scl_oe_force_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn reg_sda_pp_rd_pullup_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn reg_sda_rd_tbit_hlvl_pullup_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn reg_sda_pp_wr_pullup_en(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: read current real-time updated value 0: read latch data byte cnt value"]
    #[inline(always)]
    pub fn reg_data_byte_cnt_unlatch(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - 1: dev characteristic and address table memory clk date force on . 0 : clock gating by rd/wr."]
    #[inline(always)]
    pub fn reg_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, DEVICE_CTRL_SPEC> {
        <crate::BitWriter<'_, DEVICE_CTRL_SPEC>>::new(self, 17)
    }
}
#[doc = "`DEVICE_CTRL` register"]
pub struct DEVICE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DEVICE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1020;
}
