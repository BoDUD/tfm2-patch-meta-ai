======================================================================
 电竞大脑 Patch Meta AI 2.16.2 —— BP 教练、AI 战队、梯队、版本平衡补丁（英雄 + 4+6 装备 + 塔和龙）
 团战经理 2 / Teamfight Manager 2（游戏 0.6 及以上，Windows）
======================================================================

【这是什么】
（原名「智能BP」：2.8.1 起改叫「电竞大脑」，因为它早就不只管 BP 了。Mod 文件夹仍是
 patch_meta_ai，设置不受影响。）
一个原生 Mod：读你存档里的真实比赛（大会比赛 + 单排），算出每个英雄在当前版本、
每个位置的强度，选手的实力和熟练度，英雄之间的配合与克制；在选人界面像教练一样
告诉你该禁谁、该选谁、为什么。还会改进 AI 队伍的 BP、自动维护你的英雄梯队。
英雄联盟英雄（league Mod 的英雄）另有内置的英雄联盟经验：官方位置、阵容属性
（前排/开团/保护/消耗/突进/后期/控制）、职业赛场梯队、知名的配合和克制，
存档比赛少的时候也能给出靠谱的建议，比赛多了由你存档的数据修正。

2.16.2：修了几处会让你吃亏或白忙的地方。
· 赛季大补丁不再在赛季中间误发：以前提前备好的补丁被当成了新赛季，开着 balance_season 时可能在赛季中间出一次。
· 4+6 装备平衡回来了：原名的 4+6 文件夹里装的是能在游戏 0.8.0 跑的版本时（它这次启动的日志写了 READY），照常出。
· 国际赛认得出你在哪边了（队名后面带赛区，以前认不出，你在红方时面板建议和换位都弄反了）。
· 新设置 coach_tactics（默认关）：教练托管替你 BP 的比赛，开局时你的队伍也按模型选战术，跟 AI 队伍一样。

2.16.1：赛季大补丁默认关，想要的在设置里写 balance_season=on。

2.16.0：适配游戏 0.8.0。
· 赛季大补丁（balance_season，2.16.1 起默认关）：新赛季的第一个游戏版本，调整的英雄翻倍、幅度更大，并按职业定赛季方向——
  整体最强的那一类一起削弱 10%、最弱的一类一起加强 10%（都在正常范围里就不动）。公告标题是「电竞大脑赛季大补丁」。
· 平衡补丁只调这个存档实际能选的英雄（按最近的 BP 可选名单）：开了 LoL-only 这类只留部分英雄的 Mod，
  被拿出选人池的英雄不会再被加强、削弱，也不会出现在公告里。
· 4+6 自动认版本：游戏 0.8.0 上要启用 4+6 的 0.8.0 版两个包（官方版在 0.8.0 上不生效）；4+6 没生效时不出装备补丁。
· 比赛里的实时胜率不再乱跳，并且默认关了（要看就在设置里写 live_win_chance=on）；读档后不再连着卡十几秒；
  赛后的 MVP 高光回放时不做事。
· 0.8.0 的「记者」身份（没有自己的战队）也能用：模型、AI 选人、实时胜率照常，平衡补丁照常生效但不写公告。

2.15.7：过日时偶尔整个游戏停 5～12 秒的问题修好了：平衡账本、AI 战术记录、实时胜率记录和版本分析表改在后台写，
比赛和主界面不再等硬盘。存档关闭和退出游戏前会先写完，内容不会少。

2.15.6：海克斯大乱斗的嚎哭深渊生涯（五对五一条路）里英雄不分路了：选人的推荐和卡片上的数值不看还空着哪一路，
禁用不按路比，托管和 AI BP 不再照位置锁的规则挑，电竞大脑不排分路，选人格下面的位置标签和换位阶段的最佳换位
都不显示，推荐首发不看位置评分。普通生涯照旧。（要配合锁位置 1.3.79：它在嚎哭深渊里也不锁了。）

2.15.5：没装位置锁也能看到对手每个英雄下面正确的位置和胜率了：你自己的比赛里，对手的 AI 队由电竞大脑来排分路
（游戏的选人界面读不出哪一格是哪个英雄，游戏自己排的话标签只能收起来）。只管你这一场的对手，别的比赛不动；
装了位置锁照旧由它排；关掉 lane_tags 就不排。

2.15.4：收件箱里电竞大脑的长新闻（装备平衡）这回不用点也能滚了：2.15.2 碰到补丁日同一时刻有好几条电竞大脑的新闻
就认不出打开的是哪一条。现在电竞大脑的长新闻会挪到一个没有别的新闻的分钟（比如 00:02），已经写下的读档时挪一次。
装备平衡的说明按装备的定位写（法师装、射手装、坦克装……），说清楚这次调多少、是不是把之前的调整回调一部分，
出装胜率放在句尾。

2.15.3：教练托管默认关（coach=off）：新装时点教练托管由游戏自己的教练来选；想让它照面板的建议禁和选，
在 settings.ini 里写 coach=on。AI 智能BP（ai_bp）和 ban_pick 本来就默认关。已经在用的 settings.ini
不受影响（里面写着 coach=on）。

2.15.2：收件箱里电竞大脑的长新闻（比如装备平衡）真的能往下滚了：在左边列表里点一下那条新闻，右边就换成能滚的框。
（2.14.4 认不出游戏里打开的新闻，所以一直没生效。）

2.15.1：实时胜率的记录修好：2.15.0 判不出后台比赛谁赢（水晶被打掉后会从场上拿掉），一场都没记下，模型就一直
用默认值。现在能记了，攒够 40 场后就按你存档的比赛来算。

2.15.0：比赛中的实时胜率曲线（像转播里那样）。比赛时间下面多了一块面板：两边的胜率、一条蓝红比例条、从开局到
现在的胜率曲线；大起落时标题写原因，比如「蓝方拿下大龙 +18%」。胜率按 BP 完的阵容加上此刻的经济、人头、塔、
等级、小龙、大龙增益、活着几个人算，模型从你存档里每天模拟的比赛自己学（每场记在 Mod 文件夹的 winprob.jsonl，
攒到 40 场以后开始按自己的数据拟合，之前用一组默认值）。设置 live_win_chance（2.16.0 起默认关，要看就改成 on）。

2.14.5：选人格下面的标签跟着格子里的英雄走了。游戏把每个格子固定给一名选手（上单到辅助），英雄会在格子之间挪
（AI 队选完被排分路、你在换位阶段换），以前标签按选人顺序对格子，挪过以后就写成了别的英雄。现在排好分路以后，
每个标签写这一格的位置和坐在这里的英雄在这一路的胜率。AI 队的分路：装了锁位置照旧由它排（要锁位置 1.3.78），
没有位置锁排时由电竞大脑排（开着 ai_bp 时；2.15.5 起你这一场的对手总由它排）。你自己的换位电竞大脑跟着你的点击记；对不上、或者交给主教练换位时，
你这边的标签先收起来，不写错的。另外删掉了赛前前瞻、赛后复盘和补丁预告。

2.14.4：收件箱里电竞大脑的长新闻可以往下滚了。游戏的普通新闻正文是一个固定高度的框，大约 20 行以后就被截掉、
也滚不动；2.14.2 照官方排版的装备平衡新闻一件装备五六行，八件就放不下。现在打开电竞大脑发的新闻、字又放不下时，
正文换成能滚的框（字、字号、行高不变），装备平衡等电竞大脑的新闻都一样。

2.14.3：选人界面双方每个已选英雄的脚下多了一个小标签：位置图标和「上单 胜率 52%」——位置是电竞大脑读的这一队的
分路，胜率是模型估的这个版本它在这一路的胜率；52% 以上绿、48% 以下红。对方的位置读得没把握时，位置后面带个问号。
原来对方卡片右上角的位置进度条由它代替（设置 lane_tags，默认开）。

2.14.2：平衡补丁的说明照游戏官方补丁的口吻写。每个改动的英雄先是一句游戏自己的理由（比如「输出能力远超预期，
对手几乎没有还手的余地」「很显然，该英雄已经强势得太久了」「在赛场中几乎看不到身影」，按它是输出、坦克、奶妈还是
后期大核，以及是不是连着几个版本往同一个方向调来挑），再是一行短的「近期胜率 56%，明显偏高」；整体强度不再写在理由里，
而是和攻击力一样写成一行「整体强度: -10% → -20%」。装备改动照官方英雄补丁排版：收件箱的装备新闻先「增强」后「削弱」，
每件装备粗体名字、一句理由、一行一个数值「攻击力: 75 → 69」；百科「补丁历史」里装备那一块也改成左增强右削弱两栏、
图标格子和名字、一行一个数值，项多了可以在块里滚动。没有任何可改数值的装备（如不朽之路）不再被挑来调整。
已经写进存档的旧补丁公告保持原来的结构，只是文字换成了更短的说法；新写法从下一个平衡补丁开始。

2.14.1：3+2 第二轮禁人时，游戏交给 Mod 的选人列表会漏掉几手（那一把托管以为对方上路、下路、辅助都还空着，
所以照样禁射手）。现在同一场 BP 里记下每次看到的选人和电竞大脑自己替两边定的选人，游戏漏给的补上，托管和
AI 智能BP 都按补全后的阵容禁人。diag.log 里托管每次禁人写一行 [coach] the draft as the game lists it，
能看到游戏给了什么、补了几个。

2.14.0：① 主题版本（要先开 balance）：每隔 3 个游戏版本出一次主题版本，一类英雄（比如射手）一起加强 8%，
版本风向隔一段时间变一次。② AI 战队有风格（ai_style，默认 1）：每支队伍按自己的比赛形成风格（如「偏爱刺客
· 开团型」），开着 ai_bp 时 AI 选人往风格上靠（每手最多让出 1 个胜率点）；对方风格写在 BP 界面左下角。
（2.14.0 的赛前前瞻、赛后复盘和补丁预告 2.14.5 删掉了。）详见下面【AI 风格和主题版本】和详解第七⅞条。

2.13.3：禁用只算一个英雄会打的那几路（位置锁的位置，没装就按英雄联盟的）。对方已经拿了射手、下路有人，
就不会再去禁只打下路的射手；阿克尚、库奇这类真能换路的照样会被当成中路威胁。教练托管自己算的禁人会在 diag.log
写一行 [coach] ban board，列出禁用板前三和理由。

2.13.2：AI 队伍的战术更积极：只要模型认为更好就换（以前要明显更好才换），设置是 ai_tactics_margin
（默认 0，填 0.1 回到以前）。「收官」照旧由各队教练自己选，你自己的战术照旧不动。

2.13.1：教练托管和面板建议在 3+2 第二轮禁用时，不会再去禁对方已经不需要的位置（比如对方前三手已经
有 ADC 了还禁 ADC）。只有真能拿走对方东西的禁用才拿去推演比较，推演里也不再因为改变了自己后面的选择
而高估一个禁用。AI 智能BP 的禁用也一样。

2.13.0：平衡补丁也调防御塔、小龙、大龙的生命值（objective_balance，默认开，要先开 balance）。游戏自己
的规则补丁只在赛季开始出一次，还总嫌对局太长去砍塔血；现在电竞大脑每个版本看比赛：对局平均时长不到
19–24 分钟就给塔加血，小龙、大龙刷新以后太快被打死就加血、太久没人打就减血。比赛里按百分比加，
数据库里的数值不变。装上以后才开始记比赛，攒够了才出第一次调整（详见详解第七¾条）。

2.12.3（游戏 0.7.3）：游戏百科「英雄信息」页的「查看当前数值」重新显示补丁后的攻击力、法术强度、生命值
（这一版改到的加强绿色、削弱橙色），「查看初始数值」仍是游戏原始的。游戏 0.7.3 把这一页的英雄名字栏藏起来
以后，电竞大脑认不出这一页显示的是哪个英雄，数值就一直是原始的；比赛里的实际数值一直是补丁后的。

2.12.2：游戏百科「补丁历史」里点开一个版本，如果那一版电竞大脑改过装备，右边英雄列表下面会固定显示
一块「装备」，不用滚动：一件装备一行，写出本次和累计改动、每项数值前后、出它的英雄胜率。（游戏自己的
补丁公告没有装备这一栏，装备改动也照旧单独发在收件箱里。）

2.12.1：被平衡补丁改过的 4+6 装备，游戏百科「装备信息」页和战术界面的装备弹窗里，属性那几行显示比赛
里实际的数值（加强绿色、削弱橙色）；4+6 的文件不动。界面快照的快捷键改成 Insert（主界面的 F9 被游戏
用来打开设施）。

2.12.0：装备平衡放宽（用户反馈装备补丁太弱）。以前要等英雄改完才看装备、门槛又高，几乎不动
装备；现在装备先判（按出装英雄改动前的胜率），至少 3 个出装英雄、离 50% 超过 1 个点就调，每超
1 个点调装备数值的 10%，每版最多 8 件、单件单版最多 20%；英雄的改动再扣掉装备改动预计带来的
变化，不会砍两刀。这几个门槛都能在 settings.ini 里改（见下面的设置和详解第七条）。

2.11.1（游戏 0.7.3）：0.7.3 新加了「坦克」职业（原版的大力士、骑士、赤魇、巨盾兵、食人魔、囚徒、
重锤手、机器人，英雄联盟包和云顶包的一批前排也改成了坦克）。模型按职业比较英雄的属性，
2.11.1 起坦克自成一组（以前的版本认不出这个职业，把坦克和全体英雄放在一起比）。

----------------------------------------------------------------------
【安装】
1. 解压后把整个 patch_meta_ai 文件夹放进  <游戏目录>\mods\
   （正确的位置是 <游戏目录>\mods\patch_meta_ai\patch_meta_ai.dll）
2. 进游戏，在 Mod 菜单里启用 Patch Meta AI（含代码的 Mod 会弹一次确认），重启游戏。
3. 读档后它会在后台读比赛记录，攒够 10 场比赛后选人界面开始显示建议。
不用任何设置，装上就能用。升级时直接覆盖整个文件夹即可（你的 settings.ini
和 history 文件夹会保留）。

----------------------------------------------------------------------
【选人界面（BP）】

■ 左下角：胜率面板
  · 大数字：你现在这套阵容的胜率。
  · 下面两行：双方的阵容类型和最大缺口，例如
      我方 开团 · 缺前排        敌方 消耗 · 伤害单一
    2.14.0 起对方那一行后面还写对方队伍的风格（「敌方 消耗 · 风格 偏爱刺客 · 开团型」，见【AI 风格和主题版本】）。

■ 右下角：建议面板（四行）
  · 轮到你禁用：  禁 1 / 禁 2 / 禁 3 —— 最该禁的三个英雄
  · 对方在禁用：  敌禁? —— 对方最想禁你的三个（提前准备）
  · 选人阶段：    选 / 备 / 禁 —— 两个推荐选人 + 下一手最值得禁的
  · 第四行"敌可能"：对方下一手最可能选的三个（参考了这支队伍最近的常用英雄）
  任何禁用规则都能用（3+2 两轮禁用、一次性禁用都行）。

  禁用怎么算：不是"这个英雄多强"，而是"禁掉它，对方阵容会变差多少"。
  同位置有一样好的替代品就不值得禁；没有替代的、能打多个位置的才值得禁。
  我们自己先手能拿到的、我方选手拿手的，不会建议你去禁。

  每行右边是理由，常见的词：
    推演 xx%     3+2 规则下把这一手一直推演到 BP 结束，最终阵容的胜率（按它排序）
    无替代       这个位置没有同样好的英雄
    N路摇摆      能打多个位置
    克我方       克制我方已经选的英雄
    对方常用     对方队伍最近经常选它
    选手         对方（或我方）这个位置的选手很会玩它
    补前排 等    能补上阵容的缺口
    抢           选它的同时也让对方拿不到
    留后局       Fearless（无畏）系列赛里，后面还有对局，这种独一档的英雄先别用掉
    我方也想要   禁它我们自己也会损失

■ 无畏（Fearless）模式
  · 不用设置：开新档时「禁用/选择模式」选了「无畏」或「无畏(硬核)」，选人界面会自动识别
  · 你这边不能再选的英雄不推荐、不标价值；只有对方不能选的（普通无畏下对方用过的）照样能选，
    但不建议去禁
  · 面板标题显示本系列已锁的英雄数（Fearless N）；后面还有对局时，独一档的英雄提示"留后局"
  · AI BP 和自动 BP 也会留后局（按同一对队伍上一局用过的英雄认出无畏系列赛）

■ 英雄卡片上的数字
  · 禁用阶段：禁 x.x —— 禁掉它值多少胜率点（红色 = 值得禁）
  · 选人阶段：▲ / ▼ x.x —— 现在选它值多少胜率点（绿色 = 好，红色 = 差）

■ 估值明细
  鼠标放到英雄卡片上（或点一下），让下方的英雄信息栏显示它，
  选人格子最下面会出现一行明细：
    选 +3.1 = 中路 +2.0 · 克制 +0.5 · 阵容 +0.4 · 选手 +0.2 …
    禁 +1.2 = 对方损失 +1.5 · 我方损失 -0.3 · 无替代 · 对方常用

■ 其他
  · 敌方已选的英雄上标出它最可能打的位置和把握大小（五格条）。
  · 换位阶段，右下角改为显示五个英雄分给五名选手的最佳方式。
  · 用了 Smart Position Lock（智能位置锁定）时，被锁住的英雄不会出现在推荐里。

■ 教练托管（coach=on，默认关）
  BP 时点游戏的"教练托管"，你自己的队伍会完全照右下角面板的建议来禁和选
  （禁 1 / 选 那一行，推演和位置锁都算在内）。不影响其他队伍。
  2.15.3 起默认关（托管由游戏自己的教练选）；要用就在 settings.ini 里写 coach=on。
  F8 的 BP 复盘和 diag.log 的 [review] 行会写"教练托管决定了几手、实际照做了几手"；
  如果实际照做的少，说明别的 Mod 盖掉了它（见下面"地狱人机"）。

■ 胜率
  显示的胜率按"没参与拟合的最新比赛"校准过：模型以前偏自信，现在会往 50% 收一收，
  F8 模型页写着校准系数。

----------------------------------------------------------------------
【其他界面】
· 比赛画面（2.15.0）：比赛时间下面的实时胜率——两边的胜率、一条蓝红比例条、胜率曲线（中线以上蓝方占优），
  十秒里起落十个点以上时标题写原因（拿下大龙、拿下小龙、推塔、打赢团战）。观看、观战、回放都有。
· 战术界面：选完人后，值得改的战术选项上标 ★ 和收益。
· 首发界面：推荐五名首发（标 ★ 和位置）。
· "版本分析"页：英雄 / 组合 / 选手 / 补丁变化 / 模型，可按位置筛选、按列排序，
  选手页有训练建议。英雄表的「选手 / 阵容」两个数：它出场的比赛里，己方选手（按能力值）
  和己方其他英雄比对面强多少胜率点——表面胜率里有多少是靠这些得来的（合计超过 3 个点标红）。
  2.11.0 起梯队和平衡补丁看的是扣掉这些以后的英雄本身（真实评级）。经典界面在左侧菜单；新界面（游戏 0.7.0）在顶部标题栏右侧的按钮；
  主机布局（手柄）没有这个入口。
· 自动梯队：自动维护你队伍的 S/A/B/C/D 英雄梯队（游戏里换日后更新）。
· 版本平衡补丁（balance=on，默认关）：由本 Mod 代替游戏出补丁。游戏每出一个版本（打开时先出
  一次热修复，如 2027.4.1b），模型认为胜率离 48%–52% 最远的英雄（场次够的）按偏离多少调强或
  调弱，所有比赛里生效；改过的英雄要在新数值下打满 30 场才会再改。改动写在游戏自己的补丁公告
  里（收件箱、百科的补丁历史），也发补丁新闻；BP 和百科的英雄属性显示改动后的数值。
  2.9.0 起还能连 4+6 装备一起平衡（item_balance=on）。2.10.0 起每偏 1 个点调 2.5% 的强度（以前
  1.5%，实测每一刀只有预想的四成左右效果），很少有人选的英雄也会先小幅加强；装上后读档马上出
  一次热修复，按新规则重新校准。详细规则见下面的【版本平衡补丁详解】。
· Mod 文件夹里的 meta_report.html（用浏览器打开）：全部数字，可排序、搜索。

【F8 面板（任何界面都能按）】
按 F8 打开，再按 F8 翻下一页，最后一页后关闭；Esc 直接关闭。
  1. 梯队榜
  2. 对手侦察：下一个对手每名选手的拿手英雄、对方常用英雄、建议禁用
  3. 我的选手：每名选手当前最好的英雄
  4. 模型：比赛数、准确度检验、英雄联盟经验的权重、属性先验（哪几项属性最值钱）、
     胜率校准系数、各种阵容缺口值多少胜率、选手每项能力值多少胜率
  5. BP 复盘：上一次 BP 的每一手 —— 哪一方、选还是禁、当时对我方的价值、
     当时的建议、之后的胜率，以及你照建议走了几手

【AI 风格和主题版本（2.14.0）】
· 主题版本（balance_theme_every=3，要先开 balance）：每隔 3 个游戏版本，平衡补丁挑一类英雄一起加强，
  见详解第七⅞条。
· AI 战队有风格（ai_style=1）：每支队伍按自己最近 40 局用过的英雄形成风格——阵容偏前排、开团、保护、
  消耗、突进、后期还是控制，偏爱哪类英雄——和其他队伍比明显突出的最多两项，例如「偏爱刺客 · 开团型」，
  都不突出就是「均衡型」（少于 10 局的队伍还没有风格）。开着 ai_bp 时，AI 选人往自己的风格上靠，但只在
  差不多好的几个里挑：每一手最多让出 ai_style 个胜率点（和 ai_variety 取大的，不叠加），不会为了风格变弱。
  对方的风格也用来推测它的下一手（敌可能、推演），写在 BP 界面左下角对方阵容那一行。
  ai_style=0：AI 不照风格选（显示和推测照旧）。

----------------------------------------------------------------------
【设置（可选）】
第一次运行后 Mod 文件夹里会生成 settings.ini，用记事本改，保存几秒内生效，
不用重启游戏。删掉它会重新生成默认设置。常用的几项：

  [features]
  ban_pick=off       AI 队伍的 BP 用本 Mod 的估值（默认关；auto = 开，除非装了接管 AI 选人的 Mod）
  tier_list=auto     自动梯队（auto = 开，除非装了写梯队的 Mod）；off = 关
  coach=off          on = 教练托管时你自己的队伍按建议 BP（2.15.3 起默认关）
  ai_bp=off          AI BP：on = 所有 AI 队伍都完全按本 Mod 的建议禁和选（和面板同一套
                     排序，含 3+2 推演），盖过地狱人机等其他 BP Mod；AI 也会研究对手的常用英雄
  ai_variety=1       AI BP 每局对英雄的判断会浮动，让更多英雄有机会上场、AI 也不好猜；
                     这个数是每一手最多让出多少胜率点（0 = 永远选最佳，最大 5）
  ai_style=1         AI 战队的风格（2.14.0）：开着 ai_bp 时 AI 选人往自己的风格上靠，每一手最多为此
                     让出这么多胜率点（0 = 不照风格选，最大 5）
  ai_tactics=off     on = 由模型 BP 的 AI 队伍（AI BP）在比赛开始时也按模型选战术（战术界面上
                     ★ 的那些；比原来的好 ai_tactics_margin 以上才换）。你自己的战术不动（托管时
                     见 coach_tactics）。「收官」不改，由各队教练自己选（2.7.14 起：模型几乎都选激进，比赛被缩短）
  ai_tactics_margin=0  模型的战术要比 AI 队伍原来的好多少才换：0 = 只要更好就换（2.13.2 起），
                     0.1 = 明显更好才换（以前），0～1
  coach_tactics=off  on = 教练托管替你 BP 的比赛（coach=on、自动 BP），开局时你的队伍也按模型选战术
                     （跟 ai_tactics 给 AI 队伍的一样；「收官」还是你的教练选）；off = 用战术界面上的（2.16.2）
  balance=off        on = 由本 Mod 出版本平衡补丁，代替游戏自带的：游戏每出一个版本（打开时先出
                     一次热修复），模型认为胜率离 48%–52% 最远的英雄（场次够的，最多
                     balance_count 个）每偏 1 个点调 balance_per_point（默认 2.5%）的强度（单版最多
                     balance_max，累计最多 80%；一半在攻击/法强，一半在生命），所有比赛生效；改过的
                     英雄要在新数值下打满 30 场才会再改；场次不到 30 的冷门英雄另外先小幅加强。
                     改动写在游戏自己的补丁公告和补丁历史里，BP/百科的英雄属性显示改动后的数值。
                     开着时游戏自带的英雄补丁关掉，关掉本项时恢复游戏原来的设置。详见【版本平衡补丁详解】
  balance_count=30   每个版本最多改几个英雄（1～60；只是上限，见详解第三条）
  balance_max=20     每个英雄每个版本最多调多少（强度百分比，1～80）
  balance_per_point=2.5  胜率每偏 1 个点调多少强度（1～5；见详解第四条）
  balance_unpicked=20    每个版本最多给几个冷门英雄先加强 10%（0～60，0 = 关；不占 balance_count；
                         见详解第三条）
  item_balance=off   on = 连 4+6 装备一起平衡（要先开 balance，要装 4+6 装备包；见详解第七条）
  item_balance_count=8   每个版本最多改几件装备（1～30；2.12.0 前默认 5）
  item_balance_max=20    每件装备每个版本最多调多少（装备数值的百分比，1～50；2.12.0 前默认 10）
  item_balance_users=3   至少几个场次够的英雄出这件装备才看它（2～10；2.12.0 前固定 4）
  item_balance_band=1    出装英雄的平均胜率离 50% 多少个点以内不动（0～5；2.12.0 前固定 2）
  item_balance_per_point=10  每超出 1 个点调装备数值的百分之几（1～50；2.12.0 前固定 2）
  balance_skip=          平衡补丁永远不调整的英雄，逗号分隔，填英雄 id 或游戏里显示的名字
                         （例如 balance_skip=league_jinx, 德莱厄斯）；之前的调整马上取消
  item_balance_skip=     同上，4+6 装备（填 key 或名字，例如 无尽之刃）
  objective_balance=on   平衡补丁也调防御塔、小龙、大龙的生命值（要先开 balance；见详解第七¾条）
  objective_length=19-24 对局时长的目标（分钟）：平均比它短给塔加血，长就减
  objective_drake=60-120 小龙刷新以后活多久的目标（秒）：死得快加血，慢就减
  objective_baron=120-240 大龙的同样设置（秒）
  objective_step=15      每个版本最多调多少（百分比，1～50）
  objective_max=100      累计最多加多少（百分比，0～300；最多减到 -50%）
  balance_theme_every=3  每隔几个游戏版本出一次主题版本（热修复不算；0 = 不出；见详解第七⅞条）
  balance_theme_step=8   主题版本那一类英雄加强多少（强度百分比，1～30）
  balance_season=off     赛季大补丁（2.16.0；2.16.1 起默认关）：新赛季第一个版本调得更多、更大，按职业定赛季方向；on = 出

  [model]
  lol_prior=auto     英雄联盟经验的分量：auto = 存档比赛够多后（约 150 场大会比赛）
                     自动检验 0 / 0.5 / 1 / 2 哪个最准；0 = 不用；也可以直接填 0～3
  stats=auto         英雄从自身属性出发（攻击、法强、生命、护甲、魔抗、移速及成长）：
                     auto = 用最新的比赛检验开 / 关哪个更准；on / off
  skills=on          选手能力值进模型（每场比赛记录里选手当时的能力和位置评分）：强队常用的
                     英雄不会因为选手强被高估，梯队和平衡补丁看英雄本身；off = 关；
                     auto = 用最新的比赛检验开 / 关哪个更准

  [screen]
  draft_overlay=on   选人界面的胜率和建议（以及战术、首发界面的推荐）
  grid_values=on     英雄卡片上的数字
  panel_opacity=60   两个面板背景的不透明度（0～100）；面板在屏幕最下面一条的两角，不挡选人位，
                     那一边选满五个后背景再降到三分之一
  lane_tags=on       双方已选英雄脚下的位置和胜率（没有位置锁时，你这一场对手的分路由电竞大脑来排；嚎哭深渊生涯里不画）
  live_win_chance=off 比赛画面上比赛时间下面的实时胜率条和曲线（2.15.0；2.16.0 起默认关）；off = 不显示，也不再记录比赛
  meta_page=on       "版本分析"页（经典界面左侧菜单 / 新界面标题栏）

其余设置的说明写在 settings.ini 里每一项的上面。

----------------------------------------------------------------------
【版本平衡补丁详解（balance / item_balance）】

一、怎么打开
  在 settings.ini 的 [features] 里写 balance=on（默认关）。要连 4+6 装备一起平衡，再写
  item_balance=on（要先装 alele 的 4+6 装备包：alele_runes_and_items + alele_equipment_selection）。
  保存几秒内生效，不用重启。开着时游戏自带的英雄补丁会被关掉（游戏原来的设置存在存档里，
  把 balance 改回 off 时原样恢复）。每个存档有自己的一本账（Mod 文件夹里的 balance-<编号>.json），
  新开的存档从头开始。

二、什么时候出补丁
  · 游戏每出一个版本（收件箱里出现它的「补丁公告」）出一轮，写进游戏的那篇补丁公告里。
  · 刚打开 balance 时马上出一轮，算当前版本的热修复（如 2027.4.1b，和英雄联盟的 14.1b 一样）。
  · 游戏 60 个游戏日没出新版本时，再出一轮热修复。
  · 2.10.0：装上后第一次读档（开着 balance）时马上出一轮热修复（如 2028.2.0b），按 2.10.0 的新规则
    （下面第三、四条）重新校准，不用等游戏的下一个版本。只出这一次：账本里记着每一轮是按哪一版规则
    做的，按新规则做过一轮就不会再出。要是这时游戏正好出了新版本，就直接写进那个版本的公告，
    不再另出热修复。刚改过、还没用新数值打满 30 场的英雄这一轮照样不动。
  · 这一轮一个英雄都不用改时，不发热修复公告；游戏自己那篇公告如果完全是空的，会改成一句
    「本次版本没有英雄改动」。

三、挑哪些英雄（为什么改的个数可能比 balance_count 少）
  balance_count 只是"最多改几个"。一个英雄要同时满足下面四条才会被改：
    1. 近期场次够 30 场（本版本的场次 + 往前每个版本减半，和梯队用的一样）；
    2. 胜率在 48%～52% 之外。这里的胜率是"和这一版场上的英雄比"：模型自己的胜率是和一个谁都
       不用的"平均英雄"比的，常用英雄普遍高出好几个点（版本分析页和 meta_table.txt 里显示的就是
       模型自己的数）。所以先把这一版出场的英雄里排在正中间的那个（按出场次数算）当作 50%，
       其他英雄按它换算，再和 48%～52% 比；
    3. 上次被改之后，已经用新数值打满 30 场（刚改过的先观察，免得一个版本连砍两刀）；
    4. 还没到累计上限（±80%；2.9.0 是 ±50%）。
  满足的英雄按"离 48%～52% 有多远"排队，取前 balance_count 个。例如设了 50，但这一版只有
  20 个英雄同时满足这四条，就只改 20 个。diag.log 里每一轮都有一行写明原因，例如：
    [balance] round 4: 284 champions rated, 101 with 30 games or more, 67 of those outside
    48-52%: 30 waiting for 30 games with their new numbers, 5 at the 80% limit, 12 too close
    to the band for a step (2.5% of power a point); 20 could change, 20 changed (balance_count
    50); 20 unpicked buffs of 95 eligible (balance_unpicked 20: ...); win rates against this
    patch's field: the model's 57.4% counts as 50%
  最后那句是这一版的换算点：模型的 57.4% 在这一版算 50%。

  冷门英雄（2.10.0，balance_unpicked）：近期场次不到 30 场的英雄没法按胜率判断，以前从来不改；
  游戏自带的补丁本来会给没人用的英雄加强，可它在 balance 开着时是关掉的，所以没人选的英雄就一直
  没人选（一个 4+6 存档里 212 个英雄有 131 个不到 30 场，40 个一场没打过）。现在每一轮另外挑
  其中最多 balance_unpicked 个（默认 20，0 = 关），先加强 10%，让它们有机会上场、攒出比赛数据：
    · 只看这个存档的英雄池：保留的比赛里被选过或被禁过至少一次的（LoL-only 这类过滤掉的基础
      英雄从来没出现过，不会被加强）；
    · 和场上比的胜率不高于 50%；这条规则最多加到累计 +30%（已经 +25% 的只再加 5%）；
    · 近期场次最少的先加，场次一样的胜率低的先加；不占 balance_count 的名额；
    · 公告的原因写「近几个版本很少有人选（场次不到 30 场），先小幅加强，等有了比赛数据再按胜率
      调整。」后面照样写本次和累计强度；
    · 打满 30 场之后就按上面四条正常调整，加过头的会再砍回来。

四、每个英雄改多少
  胜率每超出 48%～52% 一个点，调 balance_per_point（默认 2.5%）的"强度"，四舍五入；单版最多
  balance_max（默认 20），累计最多 ±80%。
    胜率 55%：超出 3 个点 → 7.5，取整为削弱 8%
    胜率 60%：超出 8 个点 → 削弱 20%
    胜率 62%：超出 10 个点 → 25；balance_max=20 时这一版只削 20%，剩下的下个版本再说
    胜率 42%：低于 48% 6 个点 → 加强 15%
  还偏的话，打满 30 场后下个版本接着调，和英雄联盟一样一刀一刀来；被削过头的会再加强回来。
  模型知道每一刀改了多少：下个版本估胜率时，先按改动幅度把这个英雄的预期挪过去（每
  balance_per_point 强度 1 个胜率点，默认 -10% 约 -4 个点），再看比赛结果。2.9.0 之前只按 2 个点挪，
  刚砍过的英雄会被估高、多砍一刀。热修复按它之后打了多少场，分摊到当前版本和下个版本。
  为什么是 2.5（2.10.0 起；以前固定 1.5）：我们用一个存档 4+6 装备环境下的 2699 场比赛量了量——
  同时算上每个英雄、每个选手和红蓝方，看平衡补丁改过的强度和胜率的关系：强度每改 10%，胜率实际
  只变 2～4 个点（最可能约 2.5 个点），而每点 1.5% 等于以为会变将近 7 个点。所以以前每一刀只有
  预想的四成左右效果，被砍了好几刀的强势英雄（泰达米尔累计 -32%、克格莫 -35%）胜率还在 60% 上下。
  同一段时间我们也改过几个英雄的技能（和砍的时间重合，会让量出来的效果偏小），所以没取量出来的
  约 4%，取了偏保守的 2.5：步子是以前的 1.7 倍左右。想更猛就把 balance_per_point 调大（最大 5），
  想温和就调小（最小 1）。

五、"强度"怎么落到属性上（为什么看起来只改了一半）
  强度一半加在攻击力和法术强度上，一半加在生命值上，1 级数值和每级成长都按这个比例。
  所以"强度 -11%"在属性上是：攻击力、法术强度 -5%，生命值 -6%。单看一项会觉得只砍了一半，
  其实两项加起来才是 11%。2.9.0 起补丁公告里每个英雄的原因一栏会写明，例如：
    近期胜率约 60%，高于 48%–52% 的目标区间。本次强度 -20%（攻击力、法术强度 -10%，生命值 -10%）。
    累计强度 -40%。
  冷门英雄的加强写的是：
    近几个版本很少有人选（场次不到 30 场），先小幅加强，等有了比赛数据再按胜率调整。本次强度
    +10%（攻击力、法术强度 +5%，生命值 +5%）。
  到了累计上限会多一句「累计调整已到 ±80% 的上限。」（2.9.0 写过的公告里仍是 ±50%）。
  BP 界面和百科的英雄属性显示的是改动后的数值（这一轮改到的用加强绿 / 削弱橙标出），
  百科的「初始」数值仍是游戏原始的。

六、在哪里看
  · 收件箱「补丁」分类、百科「补丁历史」：每个英雄的属性前后对比和原因；
  · 补丁新闻：加强最多 / 削弱最多的英雄，以及你首发选手的本命英雄被改时的提醒；
  · Mod 文件夹的 diag.log：每一轮改了谁、为什么只改这么多、哪些在等 30 场；
  · meta_table.txt 第三行：最新一轮。

七、装备平衡（item_balance，2.9.0 起，需要 4+6 装备包）
  4+6 的装备数值写在它自己的程序里；英雄拿到一件装备时，身上会挂一个带着这件装备数值的效果。
  本 Mod 按补丁给拿着这件装备的英雄再挂一个修正效果：装备 -10% 就把它给的每一项数值各扣一成。
  · 挑哪些装备：看 4+6 发布的出装（每个英雄 6 件，选择器里配好的那些）。一件装备至少要有
    item_balance_users 个（默认 3）场次够的英雄在出，才看它；把这些英雄的胜率（和场上比，本轮
    英雄改动之前）按场次加权平均（每个英雄最多按 200 场算），再按出它的人数往 50% 收一收（人少
    说明不了什么）。收完后仍然离 50% 超过 item_balance_band 个点的（默认 1），每超 1 个点调装备
    数值的 item_balance_per_point%（默认 10%）。
  · 2.12.0 起装备先判：英雄的改动再扣掉装备改动预计带来的变化（装备每调 10% 按 1 个胜率点算），
    同一份偏差不会装备和英雄各砍一刀。以前（2.9.0～2.11.1）是英雄改完才看装备、4 个出装英雄、
    超出 48%～52%、每点 2%，几乎不动装备。
  · 上限：每版最多 item_balance_count 件（默认 8），每件单版最多 item_balance_max（默认 20），
    累计最多 ±50%（英雄的累计上限是 80%，装备不变）；改过的装备要等出它的英雄再打 60 场才会再改。
  · 主要用来管一类英雄一起强或一起弱：比如都出某件装备的射手一起强、都出某件装备的战士一起弱。
  · 只改数值，不改特效：疾射火炮的加射程、黑切的破甲层、守护天使的复活都不变；穿透、韧性、
    射程这类数值只能加不能减（游戏的效果只能往上加），削弱时它们不动。
  · 改动单独发一条新闻「电竞大脑装备平衡 v<版本>」，每件装备写明：出它的英雄数和平均胜率、
    本次和累计改了多少、每项数值前后（如 攻击速度 35 → 31）。装备的悬停说明是 4+6 自己画的，
    仍显示原来的数值。
  · 符文不改：几乎没有数值，都是机制效果。

七½、你在数据库里改过的数值（2.11.0）
  · 电竞大脑从来不改英雄的数值：它的调整是叠在存档里数值上的加成，补丁公告的数值、BP 和百科的
    属性、比赛里的效果都从存档里当前的数值（也就是你改过的）算。
  · 你在数据库里改了某个英雄的数值，电竞大脑会自己认出来（和它上次看到的比，Mod 文件没变而
    存档里的数值变了），马上取消它之前对这个英雄的调整，完全按你的数值来，并出一篇热修复说明
    「玩家在数据库里改了它的数值……」。之后这个英雄用你的数值打满 30 场，再照常按胜率加强削弱。
  · Mod 更新带来的数值变化（Mod 文件也变了）不算，之前的调整照旧。
  · 不想让某些英雄被调整：写 balance_skip=（英雄 id 或名字，逗号分隔），之前的调整也马上取消；
    装备写 item_balance_skip=。
  · 4+6 装备的数值在 4+6 自己的程序里，数据库改不到；装备补丁本来就是按比赛里装备实际给的
    数值乘百分比。装备补丁的新闻里，每件装备名字前带着它的图标。

七¾、防御塔和大小龙（objective_balance，2.13.0）
  · 为什么要它：游戏自己的规则补丁只在赛季开始出一次，嫌对局太长就砍塔血、加击杀金币（有的存档塔血
    4800 → 4080 → 3713），小龙、大龙只改吃到的增益，龙本身的血从来不动，对局越打越快。
  · 怎么判断：每场比赛服务端跑出结果的那一次，电竞大脑记下这一场打了多久、每条小龙和大龙什么时候
    刷新、什么时候被打死。每个版本出补丁时：
      塔看平均对局时长，比 objective_length（默认 19–24 分钟）短就加血，长就减血；
      小龙、大龙看刷新以后平均活多久（活着的总时间除以被打死的条数，打完还活着的也算），
      比 objective_drake / objective_baron（默认 60–120 秒、120–240 秒）死得快就加血，慢就减血。
    在目标里面不动；外面每个版本补差距的一半，单版最多 objective_step（15%），累计在 -50% 到
    objective_max（100%）之间。只看上次改它以后打的比赛，够 30 场、刷新过 30 条才判断。
  · 怎么生效：比赛里给塔（双子塔也算，水晶枢纽不算）、小龙（远古龙也算）、大龙挂一个只加生命上限的
    效果，当前血按比例一起加（满血还是满血）。存档和数据库里的数值不变。
  · 在哪看：单独一条新闻「电竞大脑防御塔和大小龙 v<版本>」，写明生命值前后、本次和累计、量到了什么；
    游戏百科「补丁历史」里那一版的英雄列表下面也有。
  · 你在数据库里改了塔、小龙或大龙的生命值：电竞大脑马上去掉它的百分比，按你的数值来，之后重新判断。
  · 刚装上：之前的比赛没有记录，要攒够比赛（一个版本的比赛一般就够）以后的下一个版本才出第一次调整。

七⅞、主题版本（2.14.0）
  · 主题版本：每隔 balance_theme_every 个游戏版本（默认 3；热修复不算），那个版本的补丁挑一类英雄
    （游戏自己的职业：战士、射手、法师、辅助、刺客、坦克；至少 3 个英雄的类别才挑）全部加强
    balance_theme_step（默认 8%）。最近两次主题用过的类别不再挑；挑哪一类由版本号决定，同一个版本重算
    还是同一类。balance_skip 列的英雄不加，累计上限照旧 80%。
  · 这一类英雄在这一版不再按胜率单独调；之后的版本照常按胜率判断（先用新数值打满 30 场），太强的
    再慢慢削回来。所以版本风向隔一段时间变一次，不会一直是同一批英雄。
  · 补丁公告里这些英雄的理由写主题版本，补丁新闻开头写「本版本是主题版本「射手版本」……」。
  · 已经出过几轮补丁的存档，装上后的下一个游戏版本就是第一次主题版本；balance_theme_every=0 = 不出。

八、设置一览（[features]）
  balance=off              on = 本 Mod 出版本平衡补丁（关掉游戏自带的英雄补丁）
  balance_count=30         每个版本最多改几个英雄（1～60）
  balance_max=20           每个英雄每个版本最多调多少强度（1～80，累计最多 80%）
  balance_per_point=2.5    胜率每偏 1 个点调多少强度（1～5；模型也按它预期一刀的效果）
  balance_unpicked=20      每个版本最多给几个冷门英雄先加强 10%（0～60，0 = 关；不占 balance_count）
  item_balance=off         on = 连 4+6 装备一起平衡（要先开 balance）
  item_balance_count=5     每个版本最多改几件装备（1～30）
  item_balance_max=10      每件装备每个版本最多调多少（装备数值的百分比，1～50，累计最多 50%）
  balance_skip=            永远不调整的英雄（id 或名字，逗号分隔；已有调整马上取消）
  item_balance_skip=       永远不调整的 4+6 装备（key 或名字）
  objective_balance=on     on = 平衡补丁也调防御塔、小龙、大龙的生命值（要先开 balance）
  objective_length=19-24   对局时长的目标（分钟）
  objective_drake=60-120   小龙刷新以后活多久的目标（秒）
  objective_baron=120-240  大龙刷新以后活多久的目标（秒）
  objective_step=15        每个版本最多调多少（1～50）
  objective_max=100        累计最多加多少（0～300；最多减到 -50%）
  balance_theme_every=3    每隔几个游戏版本出一次主题版本（0 = 不出；热修复不算）
  balance_theme_step=8     主题版本那一类英雄加强多少（1～30）
  balance_season=off       赛季大补丁（新赛季第一个版本：英雄翻倍、幅度 1.5 倍、按职业定方向；默认关）
  填超出范围的数会按边界算（比如 balance_count=70 按 60 算）。
  2.10.0 改了默认值（balance_count 10 → 30，balance_max 10 → 20）。settings.ini 里已经写了数的
  照你写的算，升级不会改你的文件；想用新默认值就把那两行删掉或改成 30 / 20。

九、常见问题
  · 设了 50 个只改了 20 个？——上面第三条：只有同时满足四个条件的英雄才会被改，diag.log 那一行
    写着各卡在哪一条。
  · 砍了还是很强？——2.10.0 之前主要是步子太小：每偏 1 个点只调 1.5%，实测每一刀只有预想的四成
    左右效果（见第四条），所以泰达米尔砍到 -32%、克格莫砍到 -35% 胜率还在 60% 上下。2.10.0 起
    每个点 2.5%，单版默认最多 20%，累计上限放到 80%，装上后读档马上出的热修复就按新尺度重新
    校准。刚改过的英雄仍要先用新数值打满 30 场。另外，有的英雄强在技能机制（控制、治疗、护盾、
    真实伤害），砍攻击和生命效果有限，可以开 item_balance，让装备补上一部分。
  · 装上 2.10.0 就多了一篇热修复公告（如 2028.2.0b）？——见第二条：按新规则重新校准的那一轮，
    只出这一次。
  · 没人用的英雄怎么被加强了？——见第三条的冷门英雄：场次不到 30 的先加强 10%，最多到 +30%，
    让它们有机会上场；不想要就写 balance_unpicked=0。
  · 2.9.0 之前被砍过头的英雄？——2.9.0 之前胜率没有按场上的英雄换算，常用英雄普遍被高估，有的
    英雄实际只赢 50% 左右也被砍了（之后掉到 35% 上下），很少被加强。2.9.0 起它们会被加强回来，
    装上后的头一两个版本加强会比削弱多。
  · 公告里的胜率为什么比版本分析页低？——上面第三条：补丁用的是"和这一版场上英雄比"的胜率，
    版本分析页显示的是模型自己的数。diag.log 那一行最后写着这一版的换算点。
  · 改动什么时候生效？——新的比赛开始用新数值；已经打过的比赛（包括回放）还是当时的数值。
  · 想撤销？——balance=off：之后的比赛不再加平衡效果，游戏自带的英雄补丁恢复。
  · 我在数据库里改的数值会被覆盖吗？——不会，见七½：改过的英雄马上取消之前的调整、按你的
    数值来，之后再正常判断。
  · 塔和龙的血为什么一直在加？——对局平均时长还没到 objective_length（默认 19–24 分钟），或者龙刷新
    以后还是很快被打死，每个版本就再加一点（单版最多 15%，累计最多 100%）。喜欢快节奏就把目标改小，
    不想要就写 objective_balance=off。
  · 怎么一整类英雄（比如所有射手）一起加强了？——2.14.0 的主题版本（七⅞）：每隔 3 个游戏版本挑一类
    一起加强 8%，之后照常按胜率调整。不想要就写 balance_theme_every=0。
  · 为什么有的英雄胜率很高却不是 S？——2.11.0 起评级扣掉了选手和阵容的贡献：强队常用的英雄，
    表面胜率里有一部分是选手强。版本分析页的「选手 / 阵容」两列写着各占多少。

----------------------------------------------------------------------
【和其他 Mod 一起用】
· Smart Position Lock（智能位置锁定）：推荐自动跳过它锁住的英雄，可以一起用。
  AI BP 和教练托管直接决定选谁，会按锁位置自己的位置表和规则只选排得下位置的英雄；
  英雄能打哪些位置也以锁位置的设置为准。
· Bows' Drafter's Toolbox：可以一起用，梯队自动交给它。
· Bows' Terminator Draft AI 等接管 AI 选人的 Mod：AI 的 BP 自动让给它，其他功能照常。
· 地狱人机（Hell Draft AI）：可以一起用。
    - AI 队伍的 BP 交给它；本 Mod 会按它的方式预测对方：敌可能、敌禁?、3+2 推演里
      对方都按它的偏好（AI 队伍常选常禁的、它自己统计胜率高的）来选和禁。
    - 它的"我方 AI"（ally_draft_ai）开着时，它也会接管你的教练托管。本 Mod 的教练托管
      排在最后决定，正常会以本 Mod 为准；如果 BP 复盘显示"照做的少"，在地狱人机的
      配置器（F7）里把我方 AI 关掉即可。

【出问题时】
把 Mod 文件夹里的 diag.log（以及 diag.prev.log）发给作者。
觉得卡：diag.log 里搜 "slow frame"，每一行写着那一帧哪一步、游戏的哪个接口花了多少毫秒。
按 Insert 可以把当前界面的结构写进 ui_dump_*.txt，界面显示不对时一起附上（主界面别按 F9：
游戏把 F9 当成「设施」的快捷键）。
history 文件夹是各存档比赛的备份（游戏会删掉很旧的比赛），不要删。

======================================================================
 English (short)
======================================================================
Patch Meta AI reads your save's matches and fits one model of the meta: champion
strength per patch and lane, players' strength and mastery, synergies and counters.
League of Legends champions (the "league" mod) start from built-in League knowledge
(official lanes, composition traits, competitive tiers, known combos and counters).

Install: put the patch_meta_ai folder into <game>\mods\, enable it in the Mod menu,
restart the game. Advice shows once the save has 10 matches.

Ban/pick screen: bottom left - your win chance and both sides' composition style and
gaps. Bottom right - on your ban turn the three best bans (valued by how much worse
the enemy's draft gets without the champion), on theirs the bans they want against
you, in the pick phase the best picks; a fourth row with the enemy's likely next picks.
In a 3+2 draft the candidates are played out to the end of the draft ("推演 xx%").
Cards show what banning / picking each champion is worth. Hover a card for a value
breakdown above the info panel. Coach delegation bans and picks exactly what the panel
advises (coach=on; off by default since 2.15.3), Hell Draft AI or not; with Hell Draft AI the enemy's likely picks,
bans and the lookahead follow how it drafts. Champions start from their stats
(stats=auto) and win chances are calibrated on held-out matches.

2.16.2: no season patch mid-season any more (a balance round made ahead of the game's patch counted as a new
season); the 4+6 item balance works again with the 0.8.0 port under the pack's own names; international matches
tell your side (their team names carry the region); coach_tactics (off by default): after the coach's auto BP your
team also plays the model's strategy, as the AI teams do with ai_tactics.

2.16.1: the season patch is off by default (balance_season=on to turn it on).

2.16.0 for game 0.8.0: a season patch on a new season's first game patch (balance_season): more champions, bigger
steps, and the class that wins most as a whole nerfed 10%, the one that wins least buffed 10%. Balance patches
only touch champions the save can pick (recent ban/pick lists), so champions a mod like LoL-only hides are left
alone. The 4+6 version in use is found by itself (on 0.8.0 enable its 0.8.0 pair). The live win chance no longer
jumps and is off by default (live_win_chance=on to show it), loading no longer stutters, and saves without a
team (0.8.0's reporter) work too.

2.15.7: the day advance no longer stalls for 5-12 s now and then: the balance book, the AI tactics record, the live
win chance's match rows and the meta table are written on a background thread, so the matches and the main screen
never wait for the disk. Closing a save and quitting the game wait for it, so nothing is lost.

2.15.6: in a Howling Abyss career (the Hextech pack's ARAM: one lane) champions have no lanes: picks and card
values ignore the open lanes, bans are not weighed lane by lane, the coach and AI BP no longer follow the
position lock's rule, this mod seats nobody, the lane tags and the swap phase's best seating are off and the
suggested starters ignore position ratings. Other careers are unchanged. (Smart Position Lock 1.3.79 stands
aside there too.)

2.15.5: without a position lock, your opponent's tags are right too: in your own matches this mod seats the
opponent's champions (the ban/pick screen does not tell which champion sits in which slot). Other matches
are left alone; a position lock still seats them; lane_tags=off turns it off.

2.15.4: this mod's long news in the inbox (the item balance) scroll without a click - they get a minute
of their own, so the open news is told apart from the patch day's other news. Item reasons follow the
item's role (mage, marksman, tank...), say how big the change is and when it rolls an earlier one back.

2.15.3: coach delegation is off by default - write coach=on in settings.ini to have it ban and
pick what the panel advises. AI BP (ai_bp) and ban_pick were off by default already.

2.15.0: in a match, a live win chance under the clock - both sides' numbers, a bar and the
curve so far, with the reason of a big swing ("Baron +18%"). It reads the draft's win
chance and the situation (gold, kills, towers, levels, drakes, Baron buff, champions
alive) and learns from the matches the game simulates (winprob.jsonl in the mod folder;
starting values until 40 matches). live_win_chance (off since 2.16.0).

2.14.5: once the teams are seated (an AI team after its picks, yours in the swap phase)
the tag under each pick follows the champion in that player's slot: its lane and its win
rate there. Smart Position Lock's seating is read (lock 1.3.78+); AI teams no position
lock seats are seated by this mod with ai_bp=on; your own swaps are followed click by
click (the tags go off rather than show a wrong champion). Match stories and patch
previews are gone.

2.14.4: this mod's long news in the inbox scroll (the game's simple news box is a fixed
728 px with no scroll; the item balance news of 2.14.2 runs past it).

2.14.3: under each picked champion (both teams) a tag with its lane and its estimated
win rate in that lane (green from 52%, red to 48%; a "?" when the enemy's lane read is
unsure); it replaces the enemy's lane bar (lane_tags).

2.14.2: the balance patches talk like the game's own notes: each changed champion gets one
of the game's reasons (chosen by its role and whether it was changed the same way just
before) and a short win-rate line; the overall power is a line of the notes like a stat.
Item changes are laid out like the champions' in the inbox news and the encyclopedia's
patch history (buffs and nerfs, each item's numbers one a line).

2.14.1: in the second ban phase of a 3+2 draft the game hands the mods an incomplete
pick list, so the coach and AI BP banned marksmen against a filled bottom lane. Each
draft's picks (seen, and decided by this mod for either team) are now remembered and
the missing ones filled in; diag.log shows what the game listed at each coach ban.

2.14.0: a theme patch every third game patch - one champion class buffed together
(balance_theme_every, with balance=on); every team keeps a style from its matches, which
AI BP picks lean toward (ai_style) and which shows on the ban/pick screen. (Its match
stories and patch previews were removed in 2.14.5.)

F8 anywhere: tier list, scouting, your players, the model, and a review of your last
draft. Settings: settings.ini in the mod folder (hot-reloaded). Problems: send diag.log.
