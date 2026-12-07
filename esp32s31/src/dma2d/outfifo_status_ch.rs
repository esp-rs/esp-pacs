#[doc = "Register `OUTFIFO_STATUS_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Tx FIFO full signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_full_l2_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Tx FIFO empty signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_empty_l2_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - The register stores the byte number of the data in Tx FIFO for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_cnt_l2_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bit 7 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_1b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_2b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_3b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_4b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_5b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_6b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_7b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_8b_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Tx FIFO full signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_full_l1_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Tx FIFO empty signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_empty_l1_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:21 - The register stores the byte number of the data in Tx FIFO for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_cnt_l1_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bit 22 - Tx FIFO full signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_full_l3_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Tx FIFO empty signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_empty_l3_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:28 - The register stores the byte number of the data in Tx FIFO for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_cnt_l3_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
#[doc = "`OUTFIFO_STATUS_CH%s` register"]
pub struct OUTFIFO_STATUS_CH_SPEC;
unsafe impl crate::RegisterSpec for OUTFIFO_STATUS_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0081_7f82;
}
