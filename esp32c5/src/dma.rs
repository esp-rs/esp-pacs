#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x30 - Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
    #[inline(always)]
    pub const fn in_int_ch(self, n: usize) -> IN_INT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x30 - Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
    #[inline(always)]
    pub fn in_int_ch_iter(self) -> crate::ArrayIter<IN_INT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 16, 3) }
    }
    #[doc = "0x30..0x60 - Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
    #[inline(always)]
    pub const fn out_int_ch(self, n: usize) -> OUT_INT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_INT_CH>::from_ptr(self.ptr.wrapping_add(48 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x60 - Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
    #[inline(always)]
    pub fn out_int_ch_iter(self) -> crate::ArrayIter<OUT_INT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 16, 3) }
    }
    #[doc = "0x60 - reserved"]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Miscellaneous register"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70..0x2b0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(112 + n * 192).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x2b0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(112), 192, 3) }
    }
    #[doc = "0x2dc..0x2e8 - TX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub const fn tx_ch_arb_weight_ch(self, n: usize) -> TX_CH_ARB_WEIGHT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CH_ARB_WEIGHT_CH>::from_ptr(self.ptr.wrapping_add(732 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2dc..0x2e8 - TX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub fn tx_ch_arb_weight_ch_iter(self) -> crate::ArrayIter<TX_CH_ARB_WEIGHT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(732), 40, 3) }
    }
    #[doc = "0x2e0..0x2ec - TX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn tx_arb_weight_opt_dis_ch(self, n: usize) -> TX_ARB_WEIGHT_OPT_DIS_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_ARB_WEIGHT_OPT_DIS_CH>::from_ptr(self.ptr.wrapping_add(736 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2e0..0x2ec - TX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub fn tx_arb_weight_opt_dis_ch_iter(self) -> crate::ArrayIter<TX_ARB_WEIGHT_OPT_DIS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(736), 40, 3) }
    }
    #[doc = "0x354..0x360 - RX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub const fn rx_ch_arb_weight_ch(self, n: usize) -> RX_CH_ARB_WEIGHT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CH_ARB_WEIGHT_CH>::from_ptr(self.ptr.wrapping_add(852 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x354..0x360 - RX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub fn rx_ch_arb_weight_ch_iter(self) -> crate::ArrayIter<RX_CH_ARB_WEIGHT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(852), 40, 3) }
    }
    #[doc = "0x358..0x364 - RX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn rx_arb_weight_opt_dis_ch(self, n: usize) -> RX_ARB_WEIGHT_OPT_DIS_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_ARB_WEIGHT_OPT_DIS_CH>::from_ptr(self.ptr.wrapping_add(856 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x358..0x364 - RX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub fn rx_arb_weight_opt_dis_ch_iter(self) -> crate::ArrayIter<RX_ARB_WEIGHT_OPT_DIS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(856), 40, 3) }
    }
    #[doc = "0x3ac..0x3b8 - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub const fn in_link_addr_ch(self, n: usize) -> IN_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(940 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3ac..0x3b8 - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub fn in_link_addr_ch_iter(self) -> crate::ArrayIter<IN_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(940), 4, 3) }
    }
    #[doc = "0x3b8..0x3c4 - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub const fn out_link_addr_ch(self, n: usize) -> OUT_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(952 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3b8..0x3c4 - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub fn out_link_addr_ch_iter(self) -> crate::ArrayIter<OUT_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(952), 4, 3) }
    }
    #[doc = "0x3c4 - Accessible address space start address configuration register"]
    #[inline(always)]
    pub const fn intr_mem_start_addr(self) -> INTR_MEM_START_ADDR {
        unsafe { <INTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - Accessible address space end address configuration register"]
    #[inline(always)]
    pub const fn intr_mem_end_addr(self) -> INTR_MEM_END_ADDR {
        unsafe { <INTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3dc - TX arbitration timeout configuration register"]
    #[inline(always)]
    pub const fn arb_timeout_tx(self) -> ARB_TIMEOUT_TX {
        unsafe { <ARB_TIMEOUT_TX>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x400 - TX weight arbitration enable register"]
    #[inline(always)]
    pub const fn weight_en(self) -> WEIGHT_EN {
        unsafe { <WEIGHT_EN>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - Module clock force on register"]
    #[inline(always)]
    pub const fn module_clk_en(self) -> MODULE_CLK_EN {
        unsafe { <MODULE_CLK_EN>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - Represents the address of the AHB response error."]
    #[inline(always)]
    pub const fn ahbinf_resp_err_status0(self) -> AHBINF_RESP_ERR_STATUS0 {
        unsafe { <AHBINF_RESP_ERR_STATUS0>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - Represents the AHB response error is write request."]
    #[inline(always)]
    pub const fn ahbinf_resp_err_status1(self) -> AHBINF_RESP_ERR_STATUS1 {
        unsafe { <AHBINF_RESP_ERR_STATUS1>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
    #[doc = "0x410..0x41c - Represents the address of the inlink descriptor when this descriptor is completed."]
    #[inline(always)]
    pub const fn in_done_des_addr_ch(self, n: usize) -> IN_DONE_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_DONE_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(1040 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x410..0x41c - Represents the address of the inlink descriptor when this descriptor is completed."]
    #[inline(always)]
    pub fn in_done_des_addr_ch_iter(self) -> crate::ArrayIter<IN_DONE_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1040), 8, 3) }
    }
    #[doc = "0x414..0x420 - Represents the address of the outlink descriptor when this descriptor is completed."]
    #[inline(always)]
    pub const fn out_done_des_addr_ch(self, n: usize) -> OUT_DONE_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_DONE_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(1044 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x414..0x420 - Represents the address of the outlink descriptor when this descriptor is completed."]
    #[inline(always)]
    pub fn out_done_des_addr_ch_iter(self) -> crate::ArrayIter<OUT_DONE_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1044), 8, 3) }
    }
}
#[doc = "Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
pub use self::in_int_ch::IN_INT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
pub mod in_int_ch;
#[doc = "Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
pub use self::out_int_ch::OUT_INT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
pub mod out_int_ch;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = "reserved"]
pub mod ahb_test;
#[doc = "Miscellaneous register\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "Miscellaneous register"]
pub mod misc_conf;
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
pub use self::ch::CH;
pub use crate::aes::{date, DATE};
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
pub mod ch;
#[doc = "TX channel %s arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_ch_arb_weight_ch::R), [`W`](tx_ch_arb_weight_ch::W)."]
pub type TX_CH_ARB_WEIGHT_CH = crate::Reg<tx_ch_arb_weight_ch::TX_CH_ARB_WEIGHT_CH_SPEC>;
#[doc = "TX channel %s arbitration weight configuration register"]
pub mod tx_ch_arb_weight_ch;
#[doc = "TX channel %s weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](tx_arb_weight_opt_dis_ch::R), [`W`](tx_arb_weight_opt_dis_ch::W)."]
pub type TX_ARB_WEIGHT_OPT_DIS_CH =
    crate::Reg<tx_arb_weight_opt_dis_ch::TX_ARB_WEIGHT_OPT_DIS_CH_SPEC>;
#[doc = "TX channel %s weight arbitration optimization enable register"]
pub mod tx_arb_weight_opt_dis_ch;
#[doc = "RX channel %s arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_ch_arb_weight_ch::R), [`W`](rx_ch_arb_weight_ch::W)."]
pub type RX_CH_ARB_WEIGHT_CH = crate::Reg<rx_ch_arb_weight_ch::RX_CH_ARB_WEIGHT_CH_SPEC>;
#[doc = "RX channel %s arbitration weight configuration register"]
pub mod rx_ch_arb_weight_ch;
#[doc = "RX channel %s weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](rx_arb_weight_opt_dis_ch::R), [`W`](rx_arb_weight_opt_dis_ch::W)."]
pub type RX_ARB_WEIGHT_OPT_DIS_CH =
    crate::Reg<rx_arb_weight_opt_dis_ch::RX_ARB_WEIGHT_OPT_DIS_CH_SPEC>;
#[doc = "RX channel %s weight arbitration optimization enable register"]
pub mod rx_arb_weight_opt_dis_ch;
#[doc = "Link list descriptor address configuration of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_link_addr_ch::R), [`W`](in_link_addr_ch::W)."]
pub type IN_LINK_ADDR_CH = crate::Reg<in_link_addr_ch::IN_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of RX channel %s"]
pub mod in_link_addr_ch;
#[doc = "Link list descriptor address configuration of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_link_addr_ch::R), [`W`](out_link_addr_ch::W)."]
pub type OUT_LINK_ADDR_CH = crate::Reg<out_link_addr_ch::OUT_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of TX channel %s"]
pub mod out_link_addr_ch;
#[doc = "Accessible address space start address configuration register\n\nRead-write, reset value `0`. Fields: [`R`](intr_mem_start_addr::R), [`W`](intr_mem_start_addr::W)."]
pub type INTR_MEM_START_ADDR = crate::Reg<intr_mem_start_addr::INTR_MEM_START_ADDR_SPEC>;
#[doc = "Accessible address space start address configuration register"]
pub mod intr_mem_start_addr;
#[doc = "Accessible address space end address configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_mem_end_addr::R), [`W`](intr_mem_end_addr::W)."]
pub type INTR_MEM_END_ADDR = crate::Reg<intr_mem_end_addr::INTR_MEM_END_ADDR_SPEC>;
#[doc = "Accessible address space end address configuration register"]
pub mod intr_mem_end_addr;
#[doc = "TX arbitration timeout configuration register\n\nRead-write, reset value `0`. Fields: [`R`](arb_timeout_tx::R), [`W`](arb_timeout_tx::W)."]
pub type ARB_TIMEOUT_TX = crate::Reg<arb_timeout_tx::ARB_TIMEOUT_TX_SPEC>;
#[doc = "TX arbitration timeout configuration register"]
pub mod arb_timeout_tx;
#[doc = "TX weight arbitration enable register\n\nRead-write, reset value `0`. Fields: [`R`](weight_en::R), [`W`](weight_en::W)."]
pub type WEIGHT_EN = crate::Reg<weight_en::WEIGHT_EN_SPEC>;
#[doc = "TX weight arbitration enable register"]
pub mod weight_en;
#[doc = "Module clock force on register\n\nRead-write, reset value `0`. Fields: [`R`](module_clk_en::R), [`W`](module_clk_en::W)."]
pub type MODULE_CLK_EN = crate::Reg<module_clk_en::MODULE_CLK_EN_SPEC>;
#[doc = "Module clock force on register"]
pub mod module_clk_en;
#[doc = "Represents the address of the AHB response error.\n\nRead-only, reset value `0`. Fields: [`R`](ahbinf_resp_err_status0::R)."]
pub type AHBINF_RESP_ERR_STATUS0 =
    crate::Reg<ahbinf_resp_err_status0::AHBINF_RESP_ERR_STATUS0_SPEC>;
#[doc = "Represents the address of the AHB response error."]
pub mod ahbinf_resp_err_status0;
#[doc = "Represents the AHB response error is write request.\n\nRead-only, reset value `0`. Fields: [`R`](ahbinf_resp_err_status1::R)."]
pub type AHBINF_RESP_ERR_STATUS1 =
    crate::Reg<ahbinf_resp_err_status1::AHBINF_RESP_ERR_STATUS1_SPEC>;
#[doc = "Represents the AHB response error is write request."]
pub mod ahbinf_resp_err_status1;
#[doc = "Represents the address of the inlink descriptor when this descriptor is completed.\n\nRead-only, reset value `0`. Fields: [`R`](in_done_des_addr_ch::R)."]
pub type IN_DONE_DES_ADDR_CH = crate::Reg<in_done_des_addr_ch::IN_DONE_DES_ADDR_CH_SPEC>;
#[doc = "Represents the address of the inlink descriptor when this descriptor is completed."]
pub mod in_done_des_addr_ch;
#[doc = "Represents the address of the outlink descriptor when this descriptor is completed.\n\nRead-only, reset value `0`. Fields: [`R`](out_done_des_addr_ch::R)."]
pub type OUT_DONE_DES_ADDR_CH = crate::Reg<out_done_des_addr_ch::OUT_DONE_DES_ADDR_CH_SPEC>;
#[doc = "Represents the address of the outlink descriptor when this descriptor is completed."]
pub mod out_done_des_addr_ch;
